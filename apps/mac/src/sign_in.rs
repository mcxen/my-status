use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

use device::{SignIn, session};

use crate::{Result, SERVER, agent};

const REQUEST_LIMIT: u64 = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

pub fn sign_in() -> Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let origin = format!("http://{}", listener.local_addr()?);
    let sign_in = SignIn::new(format!("{origin}/signed-in"))?;
    println!("Sign in with the browser. Press Control-C to stop waiting");
    agent::run("/usr/bin/open", &[sign_in.address(SERVER).as_ref()])?;

    let (path, browser) = callback(&listener)?;
    let opened = sign_in
        .answer(&format!("{origin}{path}"))
        .ok_or_else(|| "The sign-in was refused".into())
        .and_then(|answer| Ok(session::store(&device::open_session(SERVER, &answer)?)?));
    let message = match &opened {
        Ok(()) => "Signed in. You can close this page.".into(),
        Err(error) => format!("{error}. Try again with: my-status sign-in"),
    };
    reply(browser, &message)?;
    if opened.is_ok() {
        println!("Signed in");
    }
    opened
}

// A browser also opens connections that it never uses, and asks for an icon.
fn callback(listener: &TcpListener) -> io::Result<(String, TcpStream)> {
    loop {
        let (stream, _) = listener.accept()?;
        stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
        let mut line = String::new();
        let read = BufReader::new((&stream).take(REQUEST_LIMIT)).read_line(&mut line);
        if read.is_ok()
            && let Some(path) = signed_in_path(&line)
        {
            return Ok((path.into(), stream));
        }
    }
}

fn signed_in_path(line: &str) -> Option<&str> {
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
