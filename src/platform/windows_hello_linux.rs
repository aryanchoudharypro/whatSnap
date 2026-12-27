//! There is no Windows Hello on Linux, so locked chats use the secret code.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
	Ready,
	NotSetUp,
	Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyOutcome {
	Verified,
	Canceled,
	Failed,
}

pub fn availability() -> Availability {
	Availability::NotSetUp
}

pub fn verify(_message: String, _done: impl FnOnce(VerifyOutcome) + Send + 'static) -> bool {
	false
}
