use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

use device::{SignIn, session};

use crate::{Result, SERVER, agent};

const REQUEST_LIMIT: u64 = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

pub fn sign_in() -> Result<()> {
    // Shared owner passphrase: paste the OWNER_TOKEN set on the Worker.
    let token = match std::env::args().nth(2) {
        Some(token) => token,
        None => {
            print!("Owner passphrase: ");
            io::stdout().flush()?;
            let mut line = String::new();
            io::stdin().read_line(&mut line)?;
            line.trim().to_string()
        }
    };
    if token.is_empty() {
        return Err("Empty passphrase".into());
    }
    session::store(&token)?;
    println!("Signed in");
    Ok(())
}

// A browser also opens connections that it never uses, and asks for an icon.
fn callback(listener: &TcpListener) -> io::Result<(String, TcpStream)> {
    loop {
        let (stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
        let mut line = String::new();
        let read = BufReader::new((&stream).take(REQUEST_LIMIT)).read_line(&mut line);
        if read.is_ok()
            && let Some(path) = callback_path(&line)
        {
            return Ok((path.into(), stream));
        }
    }
}

fn callback_path(line: &str) -> Option<&str> {
    let path = line.strip_prefix("GET ")?.split(' ').next()?;
    path.starts_with("/signed-in?").then_some(path)
}

fn reply(mut browser: TcpStream, message: &str) -> io::Result<()> {
    write!(
        browser,
        "HTTP/1.1 200 OK\r\ncontent-type: text/plain; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{message}",
        message.len()
    )
}

#[cfg(test)]
mod tests {
    use std::thread;

    use super::*;

    #[test]
    fn callbacks() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let browser = thread::spawn(move || {
            drop(TcpStream::connect(address).unwrap());
            for path in ["/favicon.ico", "/signed-in?code=a&state=s"] {
                let mut stream = TcpStream::connect(address).unwrap();
                write!(stream, "GET {path} HTTP/1.1\r\n\r\n").unwrap();
                if path.starts_with("/signed-in") {
                    let mut answer = String::new();
                    stream.read_to_string(&mut answer).unwrap();
                    return answer;
                }
            }
            String::new()
        });
        let (path, stream) = callback(&listener).unwrap();
        assert_eq!(path, "/signed-in?code=a&state=s");
        reply(stream, "Signed in").unwrap();
        assert!(browser.join().unwrap().ends_with("\r\n\r\nSigned in"));
    }
}
