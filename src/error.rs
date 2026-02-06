/// Uygulama hata tipleri
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum AppError {
    /// QR kod oluşturma hatası
    QrGeneration(qrcode::types::QrError),
    /// Dosya I/O hatası
    FileIO(io::Error),
    /// Geçersiz girdi
    InvalidInput(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AppError::QrGeneration(e) => write!(f, "QR kod oluşturma hatası: {}", e),
            AppError::FileIO(e) => write!(f, "Dosya hatası: {}", e),
            AppError::InvalidInput(msg) => write!(f, "Geçersiz girdi: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<qrcode::types::QrError> for AppError {
    fn from(err: qrcode::types::QrError) -> Self {
        AppError::QrGeneration(err)
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::FileIO(err)
    }
}

pub type Result<T> = std::result::Result<T, AppError>;
