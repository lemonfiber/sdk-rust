use crate::contract::refusals::NO_SUCH_JOB;
use crate::contract::{routes, Ended, Payload, Started, KINDS};
use crate::envelope::raw;
use crate::line::succeeded;
use crate::refusal::{problem_in, refusal_of};
use crate::transport::Response;
use crate::{Envelope, Error};

/// The path of the route saying where work stands, as the contract writes it.
const A_JOB: &str = "/api/jobs/{job}";

/// Where the work one name stands for got to. A failure is an [`Error`] instead.
#[derive(Debug, Clone, PartialEq)]
pub enum JobStanding {
    /// Still going: the envelope the accepting reply carried.
    Running(Envelope<Started>),
    /// Finished: what the equivalent command answers with.
    Finished(Envelope<Payload>),
    /// Ended before it finished, and why.
    Ended(Envelope<Ended>),
}

pub(crate) fn standing_of(job: &str, answer: &Response) -> Result<JobStanding, Error> {
    if answer.status == 404 {
        let code = problem_in(&answer.body).map(|problem| problem.code);
        if code.is_none() || code.as_deref() == Some(NO_SUCH_JOB.code) {
            return Err(Error::NoSuchJob(job.to_owned()));
        }
    }
    if !succeeded(answer) {
        return Err(refusal_of(answer, None));
    }
    let envelope = raw(&answer.body)?;
    match (answer.status, envelope.kind()) {
        (202, "job") => Ok(JobStanding::Running(envelope.expect(&["job"], false)?)),
        (200, "ended") => Ok(JobStanding::Ended(envelope.expect(&["ended"], false)?)),
        (_, kind) if !KINDS.contains(&kind) => Err(Error::UnknownKind(kind.to_owned())),
        (200, kind) if finishes(kind) => Ok(JobStanding::Finished(envelope.payload()?)),
        (status, kind) => Err(Error::Unreadable(format!(
            "it is a {kind:?} document at status {status}, which says nothing of where work stands"
        ))),
    }
}

/// Whether the contract lists `kind` as one finished work answers with.
fn finishes(kind: &str) -> bool {
    kind != "job"
        && routes::ALL
            .iter()
            .any(|route| route.path == A_JOB && route.kinds.contains(&kind))
}
