pub enum Errors {
    BufferFull,
    WriteBlocked,
    NoDataAvailable
}

pub type Result<R> = core::result::Result<R, Errors>;