mod client;
mod closed_sets;
mod defaults_and_asking;
mod door;
mod examples;
mod http;
mod keys;
mod push_endpoints;
pub(crate) mod secrets;
mod stream;
mod unions;
mod wire;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use futures_util::stream as flowing;
use serde_json::{Value, json};

use crate::transport::{Failure, Method, Opened, Request, Response, Transport};
use crate::{Address, Client, Credential};

type Outcome = Result<(), Box<dyn std::error::Error>>;

pub(crate) struct Opening {
    status: u16,
    chunks: Vec<Result<Vec<u8>, Failure>>,
    hangs: bool,
}

#[derive(Default)]
pub(crate) struct Script {
    answers: Mutex<VecDeque<Result<Response, Failure>>>,
    openings: Mutex<VecDeque<Result<Opening, Failure>>>,
    sent: Mutex<Vec<Request>>,
}

#[derive(Clone, Default)]
pub(crate) struct Scripted(Arc<Script>);

impl Scripted {
    fn answering(answers: Vec<Result<Response, Failure>>) -> Self {
        Self(Arc::new(Script {
            answers: Mutex::new(answers.into()),
            ..Script::default()
        }))
    }

    fn opening(openings: Vec<Result<Opening, Failure>>) -> Self {
        Self(Arc::new(Script {
            openings: Mutex::new(openings.into()),
            ..Script::default()
        }))
    }

    fn sent(&self) -> Vec<Request> {
        self.0
            .sent
            .lock()
            .map(|sent| sent.clone())
            .unwrap_or_default()
    }

    fn record(&self, request: Request) {
        let (method, url) = (request.method.as_str(), &request.url);
        assert!(
            routed(&request),
            "{method} {url} is no route the contract lists"
        );
        if let Ok(mut sent) = self.0.sent.lock() {
            sent.push(request);
        }
    }

    fn opened(&self, request: Request) -> Result<Opened, Failure> {
        self.record(request);
        let opening = self
            .0
            .openings
            .lock()
            .ok()
            .and_then(|mut openings| openings.pop_front())
            .unwrap_or_else(|| Err(Failure::Unreachable("nothing scripted".to_owned())))?;
        let chunks = flowing::iter(opening.chunks);
        Ok(Opened {
            status: opening.status,
            headers: Vec::new(),
            body: if opening.hangs {
                Box::pin(futures_util::StreamExt::chain(chunks, flowing::pending()))
            } else {
                Box::pin(chunks)
            },
        })
    }
}

impl Transport for Scripted {
    fn send(&self, request: Request) -> impl Future<Output = Result<Response, Failure>> + Send {
        self.record(request);
        std::future::ready(
            self.0
                .answers
                .lock()
                .ok()
                .and_then(|mut answers| answers.pop_front())
                .unwrap_or_else(|| Err(Failure::Unreachable("nothing scripted".to_owned()))),
        )
    }

    fn open(&self, request: Request) -> impl Future<Output = Result<Opened, Failure>> + Send {
        std::future::ready(self.opened(request))
    }
}

/// Whether the contract lists a route at `request`'s method whose path its address fills,
/// one segment for each `{name}`.
fn routed(request: &Request) -> bool {
    let path = request
        .url
        .split_once("://")
        .and_then(|(_, rest)| rest.find('/').map(|at| &rest[at..]))
        .unwrap_or_default();
    let asked: Vec<&str> = path
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .split('/')
        .collect();
    crate::contract::routes::ALL.iter().any(|route| {
        let listed: Vec<&str> = route.path.split('/').collect();
        route.method == request.method
            && listed.len() == asked.len()
            && listed
                .iter()
                .zip(&asked)
                .all(|(part, given)| part == given || part.starts_with('{'))
    })
}

/// The contract's example envelope of `kind`.
fn example(kind: &str) -> Result<Vec<u8>, std::io::Error> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../contract/web-api/examples/kinds")
            .join(format!("{kind}.json")),
    )
}

fn enveloped(kind: &str, data: &Value) -> Vec<u8> {
    json!({ "api_version": 1, "kind": kind, "data": data })
        .to_string()
        .into_bytes()
}

fn reply(status: u16, body: Vec<u8>) -> Response {
    Response {
        status,
        headers: Vec::new(),
        body,
    }
}

fn problem(code: &str, summary: &str) -> Vec<u8> {
    enveloped(
        "error",
        &json!({
            "code": code,
            "severity": "error",
            "state": "actionable",
            "summary": summary,
            "meaning": "What it means.",
            "remedies": [],
        }),
    )
}

fn started(job: &str) -> Vec<u8> {
    enveloped("job", &json!({ "action": "restart", "job": job }))
}

fn listing() -> Value {
    json!({ "keys": [], "purposes": "", "rehearsed": false })
}

fn loopback() -> Result<Address, crate::Error> {
    Address::new("http://127.0.0.1:9000", None)
}

fn client(scripted: Scripted) -> Result<(Client, Scripted), crate::Error> {
    Ok((
        Client::with_transport(loopback()?, Credential::new("token")?, scripted.clone())?,
        scripted,
    ))
}

fn stream_of(status: u16, chunks: &[&str], hangs: bool) -> Opening {
    Opening {
        status,
        chunks: chunks
            .iter()
            .map(|chunk| Ok(chunk.as_bytes().to_vec()))
            .collect(),
        hangs,
    }
}

pub(crate) struct Silent;

impl Transport for Silent {
    async fn send(&self, _request: Request) -> Result<Response, Failure> {
        std::future::pending().await
    }

    async fn open(&self, _request: Request) -> Result<Opened, Failure> {
        std::future::pending().await
    }
}

#[test]
fn a_request_at_a_route_the_contract_does_not_list_is_told_apart() {
    let asked = |method, url: &str| Request {
        method,
        url: url.to_owned(),
        headers: Vec::new(),
        body: None,
        most: None,
    };
    let here = "http://127.0.0.1:9000";
    assert!(routed(&asked(
        Method::Delete,
        &format!("{here}/api/keys/ha")
    )));
    assert!(routed(&asked(
        Method::Get,
        &format!("{here}/api/status?form=a")
    )));
    assert!(!routed(&asked(
        Method::Post,
        &format!("{here}/api/keys/ha")
    )));
    assert!(!routed(&asked(Method::Delete, &format!("{here}/api/keys"))));
    assert!(!routed(&asked(
        Method::Delete,
        &format!("{here}/api/keys/ha/more")
    )));
    assert!(!routed(&asked(Method::Get, "no address")));
}
