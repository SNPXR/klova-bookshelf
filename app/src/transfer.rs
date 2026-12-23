use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read},
    net::{SocketAddr, UdpSocket},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

const PORT: u16 = 8787;
const MAX_UPLOAD_BYTES: u64 = 100 * 1024 * 1024;
const PAGE: &str = include_str!("../web/upload.html");
const TRANSFER_FONT: &[u8] = include_bytes!("../assets/fonts/RobotoCondensed-Regular.ttf");
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct TransferInfo {
    pub url: String,
    pub code: String,
}

pub fn start_server(destination: PathBuf) -> Result<TransferInfo, Box<dyn std::error::Error>> {
    fs::create_dir_all(&destination)?;
    let code = session_code();
    let url = format!("http://{}:{PORT}", local_ip().unwrap_or_else(|| "KINDLE-IP".into()));
    let server_code = code.clone();
    let address = SocketAddr::from(([0, 0, 0, 0], PORT));

    // Bind synchronously: don't advertise a transfer URL if the port is unavailable.
    let server = Server::http(address).map_err(|error| {
        io::Error::new(
            io::ErrorKind::AddrInUse,
            format!("could not bind wireless transfer port {PORT}: {error}"),
        )
    })?;

    thread::Builder::new()
        .name("klova-wireless-transfer".into())
        .spawn(move || {
            for request in server.incoming_requests() {
                if let Err(error) = handle(request, &destination, &server_code) {
                    eprintln!("KLOVA transfer: {error}");
                }
            }
        })?;

    Ok(TransferInfo { url, code })
}

fn make_header(name: &str, value: &str) -> io::Result<Header> {
    Header::from_bytes(name, value)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid HTTP response header"))
}

fn handle(
    mut request: Request,
    destination: &Path,
    code: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let path = request.url().split('?').next().unwrap_or("/");

    if request.method() == &Method::Get && path == "/" {
        let content_type = make_header("Content-Type", "text/html; charset=utf-8")?;
        request.respond(Response::from_string(PAGE).with_header(content_type))?;
        return Ok(());
    }

    // The upload page references this local font URL. Serve it explicitly.
    if request.method() == &Method::Get && path == "/fonts/RobotoCondensed-Regular.ttf" {
        let content_type = make_header("Content-Type", "font/ttf")?;
        request.respond(Response::from_data(TRANSFER_FONT.to_vec()).with_header(content_type))?;
        return Ok(());
    }

    if request.method() == &Method::Get && path == "/health" {
        request.respond(Response::from_string("KLOVA transfer ready"))?;
        return Ok(());
    }

    if request.method() == &Method::Put && path.starts_with("/upload/") {
        let authorised = request.headers().iter().any(|header| {
            header.field.equiv("X-Klova-Token") && header.value.as_str() == code
        });
        if !authorised {
            request.respond(
                Response::from_string("Incorrect session code")
                    .with_status_code(StatusCode(401)),
            )?;
            return Ok(());
        }

        let encoded_name = path.trim_start_matches("/upload/");
        let filename = safe_name(&decode(encoded_name));
        let extension = Path::new(&filename)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        if filename.is_empty() || !matches!(extension.as_str(), "epub" | "pdf" | "txt") {
            request.respond(
                Response::from_string("Only EPUB, PDF and TXT files are accepted")
                    .with_status_code(StatusCode(415)),
            )?;
            return Ok(());
        }

        if let Some(length) = request
            .headers()
            .iter()
            .find(|header| header.field.equiv("Content-Length"))
            .and_then(|header| header.value.as_str().parse::<u64>().ok())
        {
            if length > MAX_UPLOAD_BYTES {
                request.respond(
                    Response::from_string("File is larger than 100 MiB")
                        .with_status_code(StatusCode(413)),
                )?;
                return Ok(());
            }
        }

        let temp_path = temporary_path(destination);
        let copy_result = (|| -> io::Result<u64> {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)?;
            let mut limited_reader = request.as_reader().take(MAX_UPLOAD_BYTES + 1);
            let copied = io::copy(&mut limited_reader, &mut file)?;
            file.sync_all()?;
            Ok(copied)
        })();

        let uploaded_bytes = match copy_result {
            Ok(bytes) => bytes,
            Err(error) => {
                let _ = fs::remove_file(&temp_path);
                return Err(Box::new(error));
            }
        };

        if uploaded_bytes == 0 || uploaded_bytes > MAX_UPLOAD_BYTES {
            let _ = fs::remove_file(&temp_path);
            let status = if uploaded_bytes == 0 { 400 } else { 413 };
            request.respond(
                Response::from_string("Empty or oversized upload")
                    .with_status_code(StatusCode(status)),
            )?;
            return Ok(());
        }

        let final_path = unique_path(destination, &filename);
        if let Err(error) = fs::rename(&temp_path, &final_path) {
            let _ = fs::remove_file(&temp_path);
            return Err(Box::new(error));
        }

        request.respond(Response::from_string("Uploaded to KLOVA Bookshelf"))?;
        return Ok(());
    }

    request.respond(Response::from_string("Not found").with_status_code(StatusCode(404)))?;
    Ok(())
}

fn temporary_path(destination: &Path) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    destination.join(format!(
        ".klova-upload-{}-{}-{counter}.part",
        now(),
        std::process::id()
    ))
}

fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2])) {
                output.push(high * 16 + low);
                index += 3;
                continue;
            }
        }
        output.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn safe_name(value: &str) -> String {
    let basename = value
        .rsplit('/')
        .next()
        .unwrap_or("")
        .rsplit('\\')
        .next()
        .unwrap_or("");
    basename
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric()
                || matches!(character, '.' | '-' | '_' | ' ' | '(' | ')')
            {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim()
        .trim_matches('.')
        .to_owned()
}

fn unique_path(directory: &Path, name: &str) -> PathBuf {
    let first = directory.join(name);
    if !first.exists() {
        return first;
    }
    let stem = Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("book");
    let extension = Path::new(name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("epub");
    for index in 1..10_000 {
        let candidate = directory.join(format!("{stem} ({index}).{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    directory.join(format!("{stem}-{}.{}", now(), extension))
}

fn local_ip() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    if ip.is_unspecified() || ip.is_loopback() {
        None
    } else {
        Some(ip.to_string())
    }
}

fn session_code() -> String {
    let mut bytes = [0u8; 4];
    if File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .is_err()
    {
        bytes = (now() as u32).to_le_bytes();
    }
    format!("{:06}", u32::from_le_bytes(bytes) % 1_000_000)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
