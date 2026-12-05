//! TODO: Implement reading varint
//! TODO: Implement reading utf8 strings
//! TODO: Implement reading properties

use std::io::IoSlice;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::exc::ResultExt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
	#[error("Not enough bytes")]
	NotEnoughBytes,

	#[error("Invalid UTF8 string")]
	InvalidUtf8,

	#[error("Invalid varint")]
	InvalidVarInt,

	#[error("String too big")]
	StringTooBig,

	#[error("Write failed")]
	WriteFailed,
}

pub type Result<T> = crate::exc::Result<T, Error>;

// Reason code = Enum
// Property = Enum
// Properties = Vec<Property>
// Packet type = Enum
// Packet

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct VarInt(u32);

impl VarInt {
	
}

impl From<VarInt> for u32 {
	fn from(v: VarInt) -> Self { v.0 }
}

impl TryFrom<u32> for VarInt {
	type Error = ();

	fn try_from(v: u32) -> std::result::Result<Self, ()> {
		todo!()
	}
}

pub trait MqttRead : Sized {
	fn read<R: AsyncRead + Unpin>(rd: R) -> impl Future<Output = Result<Self>>;
}

pub trait MqttWrite {
	fn write<W: AsyncWrite + Unpin>(&self, wr: W) -> impl Future<Output = Result<()>>;
}

impl MqttRead for u16 {
	async fn read<R: AsyncRead + Unpin>(mut rd: R) -> Result<u16> {
		rd.read_u16().await.or_raise(|| Error::NotEnoughBytes)
	}
}

impl MqttWrite for u16 {
	async fn write<W: AsyncWrite + Unpin>(&self, mut wr: W) -> Result<()> {
		wr.write_u16(*self).await.or_raise(|| Error::WriteFailed)
	}
}

impl MqttRead for u32 {
	async fn read<R: AsyncRead + Unpin>(mut rd: R) -> Result<u32> {
		rd.read_u32().await.or_raise(|| Error::NotEnoughBytes)
	}
}

impl MqttWrite for u32 {
	async fn write<W: AsyncWrite + Unpin>(&self, mut wr: W) -> Result<()> {
		wr.write_u32(*self).await.or_raise(|| Error::WriteFailed)
	}
}

impl MqttRead for VarInt {
	async fn read<R: AsyncRead + Unpin>(mut rd: R) -> Result<VarInt> {
		let (mut v, mut s) = (0u32, 0);
		loop {
			let b = rd.read_u8().await.or_raise(|| Error::NotEnoughBytes)?;
			v = v | ((b as u32 & 0x7f) << s);
			if b & 0x80 == 1 { break }
			if s == 3*7 { Err(Error::InvalidVarInt)? } else { s += 7; }
		}

		Ok(Self(v))
	}
}

impl MqttWrite for VarInt {
	async fn write<W: AsyncWrite + Unpin>(&self, mut wr: W) -> Result<()> {
		let mut v = self.0;
		while v > 0 {
			let b = (v & 0x7f)as u8;
			v >>= 7;
			wr.write_u8(b | if v > 0 { 0x80 } else { 0 }).await.or_raise(|| Error::WriteFailed)?;
		}

		Ok(())
	}
}

impl MqttRead for String {
	async fn read<R: AsyncRead + Unpin>(mut rd: R) -> Result<String> {
		let len = rd.read_u16().await.or_raise(|| Error::NotEnoughBytes)?;

		if len == 0 {
			Ok(String::new())
		} else {
			let mut bytes = vec![0; len as usize];

			rd.read_exact(&mut bytes).await.or_raise(|| Error::NotEnoughBytes)?;

			let s = String::from_utf8(bytes).or_raise(|| Error::InvalidUtf8)?;

			if s.chars().all(valid_utf8_char) { Ok(s) } else { Err(Error::InvalidUtf8)? }
		}
	}
}

impl MqttWrite for String {
	async fn write<W: AsyncWrite + Unpin>(&self, wr: W) -> Result<()> {
		if !self.chars().all(valid_utf8_char) { Err(Error::InvalidUtf8)? }

		write_all_vectored(wr, &mut [
			IoSlice::new(u16::try_from(self.len()).or_raise(|| Error::StringTooBig)?.to_be_bytes().as_slice()),
			IoSlice::new(self.as_bytes())
		]).await
	}
}

// macro_rules! async_write_msg {
// 	($wr:expr, $opcode:expr, $uuid:expr, $len:expr, $($p:expr),+) => {{
// 		let msg_hdr = MessageHeader::new($opcode, $uuid, $len)?;

// 		write_all_vectored($wr, &mut [
// 			IoSlice::new(msg_hdr.to_bytes().as_slice()),
// 			$(IoSlice::new($p),)+
// 		]).await
// 	}
// }}

/// Gather write all the provided parts
async fn write_all_vectored<W: AsyncWrite + Unpin>(mut wr: W, mut parts: &mut [IoSlice<'_>]) -> Result<()> {
	while !parts.is_empty() {
		let n = wr.write_vectored(parts).await.or_raise(|| Error::WriteFailed)?;
		IoSlice::advance_slices(&mut parts, n);
	}

	Ok(())
}

fn valid_utf8_char(b: char) -> bool {
	match b as u32 {
		0..=0x001F | 0x007F..=0x009F | 0xD800..=0xDFFF | 0xFDD0..=0xFDEF => false,
		_ => {
			let t = (b as u32) & 0xFFFF;
			t != 0xFFFE && t != 0xFFFF
		}
	}
}

// /// Drains unrecognized trailing message bytes from a reader to enable reading the next message.
// async fn drain_reader_exact<R: AsyncRead + Unpin>(mut rd: R, mut n: usize) -> super::Result<()> {
// 	log::warn!("Draining unknown trailing message bytes: {n}");

// 	let mut buf = [0u8; 1024];

// 	while n > 0 {
// 		let rem = buf.len().min(n);
// 		let read = rd.read(&mut buf[..rem]).await.or_raise(|| Error::RawReadFailed)?;

// 		if read == 0 { return Err(Error::RawReadFailed.into()); }

// 		n -= read;
// 	}

// 	Ok(())
// }

// fn str_parts(v: &str) -> super::Result<([u8; 4], &[u8])> {
// 	let len = u32::try_from(v.len()).or_raise(|| Error::SizeTooBig(v.len()))?.to_le_bytes();
// 	Ok((len, v.as_bytes()))
// }

#[cfg(test)]
mod tests {
	use crate::exc::OptionExt;

	use super::{MqttRead, MqttWrite, VarInt};

	#[tokio::test]
	async fn str_serde_ok() {
		for s in ["abc".into(), "".into(), "a".repeat(65535), "\u{00EF}\u{00BB}\u{00BF}".into()] {
			let mut v = vec![];
			s.write(&mut v).await.unwrap();

			let ss = String::read(v.as_slice()).await.unwrap();
			assert_eq!(s, ss);
		}
	}

	#[tokio::test]
	async fn str_ser_fail() {
		for cr in [0..=0x001F, 0x007F..=0x009F, 0xFDD0..=0xFDEF, 0xFFFE..=0xFFFF, 0x1FFFE..=0x1FFFF] {
			for c in cr {
				#[derive(Debug, thiserror::Error)]
				#[error("invalid char: {:x}", self.0)]
				struct E(u32);

				let c = char::from_u32(c).ok_or_raise(|| E(c)).unwrap();
				let s = format!("foo:{c}");

				let mut v = vec![];
				s.write(&mut v).await.unwrap_err();
			}
		}
		// U+0000
		// U+0001..U+001F control characters
		// U+007F..U+009F control characters
		// U+D800..U+DFFF
		// Code points defined in the Unicode specification [Unicode] to be non-characters (for example U+0FFFF)
		// 0xEF 0xBB 0xBF => 0xFEFF (enforce)
	}

	#[tokio::test]
	async fn str_de_fail() {
		fn cp_to_bs(c: u32) -> ([u8; 4], usize) {
			match c {
				0x0000..=0x007F    => ([c as u8, 0, 0, 0], 1),
				0x0080..=0x07FF    => ([0xC0 | (c >> 6) as u8, 0x80 | (c & 0x3F) as u8, 0, 0], 2),
				0x0800..=0xFFFF    => ([0xE0 | (c >> 12) as u8, 0x80 | ((c >> 6) as u8 & 0x3F), 0x80 | (c as u8 & 0x3F), 0], 3),
				0x10000..=0x10FFFF => ([0xF0 | (c >> 18) as u8, 0x80 | ((c >> 12) as u8 & 0x3F), 0x80 | ((c >> 6) as u8 & 0x3F), 0x80 | (c as u8 & 0x3F)], 4),
				_ => unreachable!()
			}
		}

		for cr in [0..=0x001F, 0x007F..=0x009F, 0xD800..=0xDFFF, 0xFDD0..=0xFDEF, 0xFFFE..=0xFFFF, 0x1FFFE..=0x1FFFF] {
			for c in cr {
				let (bs, n) = cp_to_bs(c);

				let mut v = vec![0, 0, b'f', b'o', b'o'];
				v[0..2].copy_from_slice(&(n as u16).to_be_bytes());
				v.resize(v.len() + n, 0);
				v[5..].copy_from_slice(&bs[..n]);

				let r = String::read(v.as_slice()).await;
				assert!(r.is_err(), "{c} {v:?} {r:?}");
			}
		}
	}

	#[test]
	fn varint_serde_ok() {
		for i in 0..32 {
			for j in 0..17 {
				let n = (1 << i) + j;
				
			}
		}
		todo!()
	}

	#[test]
	fn varint_serde_fail() {
		todo!()
	}
}
