//! Error handling utilities, primarily a stacked error implementation for providing error context
//!
//! Inspired by:
//! - exn crate
//! - https://greptime.com/blogs/2024-05-07-error-rust
//! - https://fast.github.io/blog/stop-forwarding-errors-start-designing-them/

use std::fmt::Write;

/// An generic error type that can hold an error chain with source locations.
pub struct Exc<E : AnyError> {
	frames:  Vec<Frame>,
	_marker: std::marker::PhantomData<E>,
}

/// An alias for a Result with an Exc-wrapped error
pub type Result<T, E> = std::result::Result<T, Exc<E>>;

/// A shortcut for `Ok::<_, Exc<E>>(value)` in cases where type inference fails
#[expect(non_snake_case)]
pub fn Ok<T, E: AnyError>(v: T) -> Result<T, E> { Result::Ok(v) }

/// To be wrappable in an Exc, an error has to satisfy this trait via blanket impl below
pub trait AnyError : std::error::Error + std::any::Any + Send + Sync + 'static {}

impl<T> AnyError for T where T: std::error::Error + std::any::Any + Send + Sync + 'static {}

impl<E: AnyError> Exc<E> {
	/// Wraps the given error into an Exc
	#[track_caller]
	pub fn new(err: E) -> Self {
		struct SourceError(String);

		impl std::fmt::Display for SourceError {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(f) }
		}
		impl std::fmt::Debug for SourceError {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { self.0.fmt(f) }
		}
		impl std::error::Error for SourceError {}

		let location = std::panic::Location::caller();

		let mut frames = Vec::new();
		let mut curr = err.source();

		while let Some(e) = curr {
			frames.push(Frame { error: Box::new(SourceError(e.to_string())), location: None });
			curr = e.source();
		}

		frames.insert(0, Frame {	error: Box::new(err), location: Some(location) });

		Self { frames, _marker: std::marker::PhantomData }
	}

	/// Raises a new error on top of the current one
	#[track_caller]
	pub fn raise<T: AnyError>(mut self, err: T) -> Exc<T> {
		assert!(err.source().is_none());

		let mut err_stk = Exc::new(err);

		err_stk.frames.append(&mut self.frames);
		err_stk
	}

	/// Returns the topmost error as E
	pub fn as_error(&self) -> &E {
		self.frames.first().unwrap().as_any().downcast_ref().expect("error type must match")
	}
}

impl<E: AnyError> From<E> for Exc<E> {
	#[track_caller]
	fn from(e: E) -> Self { Exc::new(e) }
}

/// Displays the condensed error stack: `top error - bottom error' (if the bottom error exists)
impl<E: AnyError> std::fmt::Display for Exc<E> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self.frames.len() {
			1 => write!(f, "{}", self.frames[0].error),
			_ => write!(f, "{} - {}", self.frames[0].error, self.frames.last().unwrap().error),
		}
	}
}

/// Displays the full error stack, one error per line
impl<E: AnyError> std::fmt::Debug for Exc<E> {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		self.frames.iter().enumerate().try_for_each(|(i, e)| {
			if i > 0 { f.write_char('\n')?; }
			match e.location {
				Some(l) => write!(f, "{i}: {}, at {}:{}:{}", e.error, l.file(), l.line(), l.column()),
				None => write!(f, "{i}: {}", e.error),
			}
		})
	}
}

/// A single exception frame = error + source location
struct Frame {
	error:    Box<dyn AnyError>,
	location: Option<&'static std::panic::Location<'static>>,
}

impl Frame {
	pub fn as_any(&self) -> &dyn std::any::Any { &*self.error }
}

/// Extension point: make Exc from Option::None
pub trait OptionExt {
	type Some;
	fn ok_or_raise<A, F>(self, err: F) -> Result<Self::Some, A> where A: AnyError, F: FnOnce() -> A;
}

impl<T> OptionExt for Option<T> {
	type Some = T;

	#[track_caller]
	fn ok_or_raise<A, F>(self, err: F) -> Result<T, A> where A: AnyError, F: FnOnce() -> A {
		if let Some(v) = self { Ok(v) } else { Result::Err(err().into()) }
	}
}

/// Extension point: make Exc from Result::Err with an additional error as context
pub trait ResultExt {
	type Success;
	type Error : AnyError;

 	fn or_raise<A, F>(self, err: F) -> Result<Self::Success, A> where A: AnyError, F: FnOnce() -> A;
}

impl<T, E: AnyError> ResultExt for std::result::Result<T, E> {
	type Success = T;
	type Error = E;

	#[track_caller]
	fn or_raise<A, F>(self, err: F) -> Result<Self::Success, A> where A: AnyError, F: FnOnce() -> A {
		match self {
			std::result::Result::Ok(v) => Ok(v),
			Err(e)                     => Result::Err(Exc::new(e).raise(err())),
		}
	}
}

/// Extension point: make Exc from an existing exc::Result, attaching an additional error as context
impl<T, E: AnyError> ResultExt for std::result::Result<T, Exc<E>> {
	type Success = T;
	type Error = E;

	#[track_caller]
	fn or_raise<A, F>(self, err: F) -> Result<Self::Success, A> where A: AnyError, F: FnOnce() -> A {
		match self {
			std::result::Result::Ok(v) => Ok(v),
			Err(e) => Err(e.raise(err())),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::{Exc, OptionExt, ResultExt};

	#[test]
	fn exc_new() {
		let exc = Exc::new(std::io::Error::other("something"));
		let exc_dbg = dbg_lines(&exc);

		assert_eq!(exc.to_string(), "something");
		assert_eq!(exc_dbg.len(), 1);
		assert!(exc_dbg[0].starts_with("0: something, at "));
	}

	#[test]
	fn exc_into() {
		#[derive(Debug, thiserror::Error)]
		#[error("an error occurred")]
		struct MyErr;

		let exc : Exc<_> = std::io::Error::other(MyErr).into();
		let exc_dbg = dbg_lines(&exc);

		assert_eq!(exc.to_string(), "an error occurred");
		assert_eq!(exc_dbg.len(), 1);
		assert!(exc_dbg[0].starts_with("0: an error occurred, at "));
	}

	#[test]
	fn exc_source() {
		#[derive(Debug)]
		struct MyErr(Box<dyn std::error::Error + Send + Sync + 'static>);

		impl std::fmt::Display for MyErr {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "my error") }
		}

		impl std::error::Error for MyErr {
			fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { Some(self.0.as_ref()) }
		}

		let exc : Exc<_> = MyErr(MyErr(std::io::Error::other("foo").into()).into()).into();
		let exc_dbg = dbg_lines(&exc);

		assert_eq!(exc.to_string(), "my error - foo");
		assert_eq!(exc_dbg.len(), 3);
		assert!(exc_dbg[0].starts_with("0: my error, at "));
		assert!(exc_dbg[1].starts_with("1: my error"));
		assert!(exc_dbg[2].starts_with("2: foo"));
	}

	#[test]
	fn err_raise() {
		#[derive(Debug, thiserror::Error)]
		#[error("my error")]
		struct MyError;

		let err = std::io::Error::other("bad things");
		let err = Exc::new(err);
		let err = err.raise(MyError);

		assert_eq!(err.to_string(), "my error - bad things");

		let err_dbg = dbg_lines(err);

		assert_eq!(err_dbg.len(), 2);
		assert!(err_dbg[0].starts_with("0: my error, at "));
		assert!(err_dbg[1].starts_with("1: bad things, at "))
	}

	#[test]
	fn err_opt_ok_or_raise() {
		#[derive(Debug, thiserror::Error)]
		#[error("no sep")]
		struct NoSepError;

		let err = "lalalal".split_once(";").ok_or_raise(|| NoSepError).unwrap_err();

		assert_eq!(err.to_string(), "no sep");

		let err_dbg = dbg_lines(err);

		assert_eq!(err_dbg.len(), 1);
		assert!(err_dbg[0].starts_with("0: no sep, at "));
	}

	#[test]
	fn err_res_or_raise() {
		#[derive(Debug, thiserror::Error)]
		#[error("invalid int")]
		struct InvalidIntError;

		let err = i64::from_str_radix("hhahahah", 10).or_raise(|| InvalidIntError).unwrap_err();

		assert_eq!(err.to_string(), "invalid int - invalid digit found in string");

		let err_dbg = dbg_lines(err);

		assert_eq!(err_dbg.len(), 2);
		assert!(err_dbg[0].starts_with("0: invalid int, at "));
		assert!(err_dbg[1].starts_with("1: invalid digit found in string, at "));
	}

	fn dbg_lines(e: impl std::fmt::Debug) -> Vec<String> {
		format!("{e:?}").lines().map(str::to_string).collect()
	}
}
