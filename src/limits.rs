//! Limits on hostile input.
//!
//! Each limit is enforced where the decoder reads the field it bounds, and exceeding one is a
//! [`DecodeError`](crate::DecodeError). [`Limits::peer_message_bytes`], the bound on a peer
//! message's frame length by its code, allows a reader to skip a frame based on its header,
//! without reading the frame in.

use crate::codes::PeerCode;
use crate::frame::FrameKind;

/// Maximum frame `len` on the server connection, in bytes.
pub const LIMIT_SERVER_MESSAGE_BYTES: u32 = 64 << 20;
/// Maximum frame `len` of a browse response, in bytes.
///
/// The browse response is the one peer message that a large share makes large. This is the
/// default of [`Limits::browse_message_bytes`].
pub const LIMIT_BROWSE_MESSAGE_BYTES: u32 = 256 << 20;
/// Maximum frame `len` of a small peer message, in bytes.
///
/// A small peer message is made of a few integers and strings. Every peer message is of this kind
/// except the compressed responses and the user info.
pub const LIMIT_PEER_SMALL_MESSAGE_BYTES: u32 = 256 << 10;
/// Maximum frame `len` on distributed connections, in bytes.
pub const LIMIT_DISTRIBUTED_MESSAGE_BYTES: u32 = 64 << 10;
/// Maximum `len` of the first frame on an inbound socket, in bytes.
pub const LIMIT_INIT_MESSAGE_BYTES: u32 = 4 << 10;
/// Maximum decompressed size of a browse response, in bytes.
///
/// This is the default of [`Limits::inflated_browse_bytes`].
pub const LIMIT_INFLATED_BROWSE_BYTES: usize = 1 << 30;
/// Maximum decompressed size of a folder contents response, in bytes.
///
/// This is the default of [`Limits::inflated_folder_bytes`].
pub const LIMIT_INFLATED_FOLDER_BYTES: usize = 128 << 20;
/// Maximum decompressed size of a search response, in bytes.
///
/// Any peer that saw the search can send a search response. This is the default of
/// [`Limits::inflated_search_bytes`].
pub const LIMIT_INFLATED_SEARCH_BYTES: usize = 16 << 20;
/// Maximum length of a single string, in bytes.
///
/// Applies to every string, chat messages included, except the user-info description and the
/// login greeting, which [`LIMIT_DESCRIPTION_BYTES`] bounds.
pub const LIMIT_STRING_BYTES: usize = 64 << 10;
/// Maximum length of a description or greeting, in bytes.
///
/// Applies to the user-info description and the login greeting.
pub const LIMIT_DESCRIPTION_BYTES: usize = 256 << 10;
/// Maximum length of the picture in an
/// [`InfoResponse`](crate::PeerMessage::InfoResponse), in bytes.
pub const LIMIT_USER_INFO_PICTURE_BYTES: usize = 16 << 20;
/// Maximum number of files in one browse or folder response.
///
/// The count is the total over the response. This is the default of
/// [`Limits::files_per_response`].
pub const LIMIT_FILES_PER_RESPONSE: usize = 5_000_000;
/// Maximum number of files in one search response.
///
/// The count is the total over the response, locked files included. Any peer that saw the search
/// can send a search response. This is the default of [`Limits::files_per_search_response`].
pub const LIMIT_FILES_PER_SEARCH_RESPONSE: usize = 10_000;
/// Maximum number of directories in one response.
///
/// The count is the total over one browse or folder response. This is the default of
/// [`Limits::directories_per_response`].
pub const LIMIT_DIRECTORIES_PER_RESPONSE: usize = 4_000_000;
/// Maximum `n_attributes` of one file.
pub const LIMIT_ATTRIBUTES_PER_FILE: usize = 64;

/// Limits that an operator can configure.
///
/// Every other limit is a constant. A value starts as [`Limits::DEFAULT`] and is changed with the
/// `with_*` methods or by assigning its fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Limits {
  /// Maximum frame `len` of a browse response, in bytes.
  pub browse_message_bytes: u32,
  /// Maximum decompressed size of a browse response, in bytes.
  pub inflated_browse_bytes: usize,
  /// Maximum decompressed size of a folder contents response, in bytes.
  pub inflated_folder_bytes: usize,
  /// Maximum decompressed size of a search response, in bytes.
  pub inflated_search_bytes: usize,
  /// Maximum number of files in one browse or folder response.
  ///
  /// The count is the total over the response.
  pub files_per_response: usize,
  /// Maximum number of files in one search response.
  ///
  /// The count is the total over the response, locked files included.
  pub files_per_search_response: usize,
  /// Maximum number of directories in one browse or folder response.
  ///
  /// The count is the total over the response.
  pub directories_per_response: usize,
}

impl Limits {
  /// Limits with each field set to its `LIMIT_*` constant.
  pub const DEFAULT: Self = Self {
    browse_message_bytes: LIMIT_BROWSE_MESSAGE_BYTES,
    inflated_browse_bytes: LIMIT_INFLATED_BROWSE_BYTES,
    inflated_folder_bytes: LIMIT_INFLATED_FOLDER_BYTES,
    inflated_search_bytes: LIMIT_INFLATED_SEARCH_BYTES,
    files_per_response: LIMIT_FILES_PER_RESPONSE,
    files_per_search_response: LIMIT_FILES_PER_SEARCH_RESPONSE,
    directories_per_response: LIMIT_DIRECTORIES_PER_RESPONSE,
  };

  /// Returns the limits with [`browse_message_bytes`](Self::browse_message_bytes) set to `bytes`.
  #[must_use]
  pub const fn with_browse_message_bytes(mut self, bytes: u32) -> Self {
    self.browse_message_bytes = bytes;
    self
  }

  /// Returns the limits with [`inflated_browse_bytes`](Self::inflated_browse_bytes) set to `bytes`.
  #[must_use]
  pub const fn with_inflated_browse_bytes(mut self, bytes: usize) -> Self {
    self.inflated_browse_bytes = bytes;
    self
  }

  /// Returns the limits with [`inflated_folder_bytes`](Self::inflated_folder_bytes) set to `bytes`.
  #[must_use]
  pub const fn with_inflated_folder_bytes(mut self, bytes: usize) -> Self {
    self.inflated_folder_bytes = bytes;
    self
  }

  /// Returns the limits with [`inflated_search_bytes`](Self::inflated_search_bytes) set to `bytes`.
  #[must_use]
  pub const fn with_inflated_search_bytes(mut self, bytes: usize) -> Self {
    self.inflated_search_bytes = bytes;
    self
  }

  /// Returns the limits with [`files_per_response`](Self::files_per_response) set to `count`.
  #[must_use]
  pub const fn with_files_per_response(mut self, count: usize) -> Self {
    self.files_per_response = count;
    self
  }

  /// Returns the limits with [`files_per_search_response`](Self::files_per_search_response) set to
  /// `count`.
  #[must_use]
  pub const fn with_files_per_search_response(mut self, count: usize) -> Self {
    self.files_per_search_response = count;
    self
  }

  /// Returns the limits with [`directories_per_response`](Self::directories_per_response) set to
  /// `count`.
  #[must_use]
  pub const fn with_directories_per_response(mut self, count: usize) -> Self {
    self.directories_per_response = count;
    self
  }

  /// Returns the largest accepted frame `len` for `kind`, in bytes.
  pub fn frame_bytes(&self, kind: FrameKind) -> u32 {
    // a frame is its 4-byte prefix and `len` bytes in one slice, which holds at most isize::MAX
    let addressable = u32::try_from(isize::MAX as usize - 4).unwrap_or(u32::MAX);
    let limit = match kind {
      FrameKind::Server => LIMIT_SERVER_MESSAGE_BYTES,
      // the longest any peer message may be; one longer than its own code allows is skipped
      FrameKind::Peer => [
        PeerCode::BrowseResponse,
        PeerCode::FolderContentsResponse,
        PeerCode::SearchResponse,
        PeerCode::InfoResponse,
      ]
      .into_iter()
      .map(|code| self.peer_message_bytes(code))
      .fold(LIMIT_PEER_SMALL_MESSAGE_BYTES, u32::max),
      FrameKind::Distributed => LIMIT_DISTRIBUTED_MESSAGE_BYTES,
      FrameKind::Init => LIMIT_INIT_MESSAGE_BYTES,
    };
    limit.min(addressable)
  }

  /// Returns the largest decompressed size for `code`, in bytes.
  ///
  /// Returns `None` for a message that is not compressed.
  pub fn inflated_bytes(&self, code: PeerCode) -> Option<usize> {
    match code {
      PeerCode::BrowseResponse => Some(self.inflated_browse_bytes),
      PeerCode::FolderContentsResponse => Some(self.inflated_folder_bytes),
      PeerCode::SearchResponse => Some(self.inflated_search_bytes),
      _ => None,
    }
  }

  /// Returns the longest frame `len` for `code`, in bytes.
  ///
  /// The bound is the browse limit for a browse response, room for the inflate limit for the
  /// other compressed responses, room for the longest description and picture for the user info,
  /// and the small-message limit for every other message. The peer message decoders reject a
  /// longer frame.
  pub fn peer_message_bytes(&self, code: PeerCode) -> u32 {
    let payload = match code {
      PeerCode::BrowseResponse => return self.browse_message_bytes,
      PeerCode::FolderContentsResponse => zlib_bound(self.inflated_folder_bytes),
      PeerCode::SearchResponse => zlib_bound(self.inflated_search_bytes),
      // the description and picture lengths, the picture flag, the slots and queue, the free
      // slot flag and the upload permission
      PeerCode::InfoResponse => {
        (4 + 4 + 1 + 4 + 4 + 1 + 4)
          + LIMIT_DESCRIPTION_BYTES as u64
          + LIMIT_USER_INFO_PICTURE_BYTES as u64
      }
      _ => return LIMIT_PEER_SMALL_MESSAGE_BYTES,
    };
    // a frame length has 32 bits, so a bound past them lets every length through
    u32::try_from(payload.saturating_add(FrameKind::Peer.code_width() as u64)).unwrap_or(u32::MAX)
  }
}

/// the most a zlib stream of `inflated` bytes takes, by zlib's `compressBound`; saturates, since
/// a limit near `usize::MAX` means no limit
fn zlib_bound(inflated: usize) -> u64 {
  let n = inflated as u64;
  [n >> 12, n >> 14, n >> 25, 13]
    .into_iter()
    .fold(n, u64::saturating_add)
}

impl Default for Limits {
  fn default() -> Self {
    Self::DEFAULT
  }
}

#[cfg(test)]
mod tests {
  use std::io::Read;

  use flate2::Compression;
  use flate2::bufread::ZlibEncoder;

  use super::*;

  #[test]
  fn an_incompressible_response_at_its_inflate_limit_fits_its_frame_bound() {
    let limits = Limits {
      inflated_search_bytes: 200_000,
      ..Limits::DEFAULT
    };
    // xorshift output, which deflate cannot shrink
    let mut state = 0x2545_f491_u32;
    let body: Vec<u8> = (0..limits.inflated_search_bytes)
      .map(|_| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as u8
      })
      .collect();
    let mut compressed = Vec::new();
    ZlibEncoder::new(body.as_slice(), Compression::default())
      .read_to_end(&mut compressed)
      .unwrap();
    assert!(compressed.len() > body.len());
    let len = 4 + compressed.len() as u32;
    assert!(len <= limits.peer_message_bytes(PeerCode::SearchResponse));
  }

  #[test]
  fn the_with_methods_set_their_fields_in_a_const() {
    const LIMITS: Limits = Limits::DEFAULT
      .with_browse_message_bytes(1)
      .with_inflated_browse_bytes(2)
      .with_inflated_folder_bytes(3)
      .with_inflated_search_bytes(4)
      .with_files_per_response(5)
      .with_files_per_search_response(6)
      .with_directories_per_response(7);
    let expected = Limits {
      browse_message_bytes: 1,
      inflated_browse_bytes: 2,
      inflated_folder_bytes: 3,
      inflated_search_bytes: 4,
      files_per_response: 5,
      files_per_search_response: 6,
      directories_per_response: 7,
    };
    assert_eq!(LIMITS, expected);
  }

  #[test]
  fn an_inflate_limit_of_usize_max_lets_every_frame_length_through() {
    let limits = Limits {
      inflated_search_bytes: usize::MAX,
      ..Limits::DEFAULT
    };
    assert_eq!(
      limits.peer_message_bytes(PeerCode::SearchResponse),
      u32::MAX
    );
    assert_eq!(limits.frame_bytes(FrameKind::Peer), u32::MAX);
  }

  #[test]
  fn the_peer_frame_bound_is_the_largest_message_bound() {
    let limits = Limits {
      browse_message_bytes: 1024,
      ..Limits::DEFAULT
    };
    assert_eq!(limits.peer_message_bytes(PeerCode::BrowseResponse), 1024);
    assert_eq!(
      limits.frame_bytes(FrameKind::Peer),
      limits.peer_message_bytes(PeerCode::FolderContentsResponse)
    );
    assert_eq!(
      limits.peer_message_bytes(PeerCode::TransferRequest),
      LIMIT_PEER_SMALL_MESSAGE_BYTES
    );
    assert_eq!(
      Limits::DEFAULT.frame_bytes(FrameKind::Peer),
      LIMIT_BROWSE_MESSAGE_BYTES
    );
  }
}
