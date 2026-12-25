//! Logical IME composition state.

pub const IME_MAX_BYTES: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImeComposition {
    pub text: String,
    pub cursor: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImeError {
    TooLong { max_bytes: usize },
    InvalidCursor,
}

#[derive(Debug, Clone, Default)]
pub struct ImeState {
    composition: Option<ImeComposition>,
}

impl ImeState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn preedit(&mut self, text: &str, cursor: Option<usize>) -> Result<(), ImeError> {
        if text.len() > IME_MAX_BYTES {
            return Err(ImeError::TooLong { max_bytes: IME_MAX_BYTES });
        }
        if let Some(index) = cursor {
            if index > text.len() || !text.is_char_boundary(index) {
                return Err(ImeError::InvalidCursor);
            }
        }
        self.composition = Some(ImeComposition { text: text.to_owned(), cursor });
        Ok(())
    }

    pub fn commit(&mut self, text: &str) -> Result<Option<String>, ImeError> {
        if text.len() > IME_MAX_BYTES {
            return Err(ImeError::TooLong { max_bytes: IME_MAX_BYTES });
        }
        self.composition = None;
        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text.to_owned()))
        }
    }

    pub fn cancel(&mut self) {
        self.composition = None;
    }

    pub fn composition(&self) -> Option<&ImeComposition> {
        self.composition.as_ref()
    }
}
