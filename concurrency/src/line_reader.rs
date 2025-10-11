use std::io;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};

pub struct LinesReader {
    pub stream: DuplexStream,
    pub bytes: Vec<u8>,
    pub buf: [u8; 1],
}

impl LinesReader {
    pub fn new(stream: DuplexStream) -> Self {
        Self { stream, bytes: Vec::new(), buf: [0] }
    }

    pub async fn next(&mut self) -> io::Result<Option<String>> {
        self.buf = [0];
        while self.stream.read(&mut self.buf[..]).await? != 0 {
            self.bytes.push(self.buf[0]);
            if self.buf[0] == b'\n' {
                break;
            }
        }
        if self.bytes.is_empty() {
            return Ok(None);
        }
        let raw = std::mem::take(&mut self.bytes);
        let s = String::from_utf8(raw)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "not UTF-8"))?;
        Ok(Some(s))
    }
}

pub async fn slow_copy(source: String, mut dest: DuplexStream) -> io::Result<()> {
    for b in source.bytes() {
        dest.write_u8(b).await?;
        tokio::time::sleep(Duration::from_millis(10)).await
    }
    Ok(())
}
