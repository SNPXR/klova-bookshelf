use std::{fs, fs::File, io::{Read, Write}, net::{SocketAddr, UdpSocket}, path::{Path, PathBuf}, thread, time::{SystemTime, UNIX_EPOCH}};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};
const PORT: u16 = 8787;
const MAX_UPLOAD_BYTES: u64 = 100 * 1024 * 1024;
const PAGE: &str = include_str!("../web/upload.html");
pub struct TransferInfo { pub url: String, pub code: String }

pub fn start_server(destination: PathBuf) -> Result<TransferInfo, Box<dyn std::error::Error>> {
    fs::create_dir_all(&destination)?;
    let code = session_code();
    let url = format!("http://{}:{PORT}", local_ip().unwrap_or_else(|| "KINDLE-IP".into()));
    let server_code = code.clone();
    thread::Builder::new().name("klova-wireless-transfer".into()).spawn(move || {
        let address = SocketAddr::from(([0,0,0,0], PORT));
        let Ok(server) = Server::http(address) else { eprintln!("KLOVA could not bind port {PORT}"); return; };
        for request in server.incoming_requests() {
            if let Err(err) = handle(request, &destination, &server_code) { eprintln!("KLOVA transfer: {err}"); }
        }
    })?;
    Ok(TransferInfo { url, code })
}

fn handle(mut request: Request, destination: &Path, code: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = request.url().split('?').next().unwrap_or("/");
    if request.method() == &Method::Get && path == "/" {
        let h = Header::from_bytes("Content-Type", "text/html; charset=utf-8")?;
        request.respond(Response::from_string(PAGE).with_header(h))?; return Ok(());
    }
    if request.method() == &Method::Get && path == "/health" {
        request.respond(Response::from_string("KLOVA transfer ready"))?; return Ok(());
    }
    if request.method() == &Method::Put && path.starts_with("/upload/") {
        let authorised = request.headers().iter().any(|h| h.field.equiv("X-Klova-Token") && h.value.as_str() == code);
        if !authorised { request.respond(Response::from_string("Incorrect session code").with_status_code(StatusCode(401)))?; return Ok(()); }
        let filename = safe_name(&decode(path.trim_start_matches("/upload/")));
        let ext = Path::new(&filename).extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
        if filename.is_empty() || !matches!(ext.as_str(), "epub" | "pdf" | "txt") {
            request.respond(Response::from_string("Only EPUB, PDF and TXT files are accepted").with_status_code(StatusCode(415)))?; return Ok(());
        }
        if let Some(len) = request.headers().iter().find(|h| h.field.equiv("Content-Length")).and_then(|h| h.value.as_str().parse::<u64>().ok()) {
            if len > MAX_UPLOAD_BYTES { request.respond(Response::from_string("File is larger than 100 MiB").with_status_code(StatusCode(413)))?; return Ok(()); }
        }
        let mut body = Vec::new(); request.as_reader().take(MAX_UPLOAD_BYTES + 1).read_to_end(&mut body)?;
        if body.is_empty() || body.len() as u64 > MAX_UPLOAD_BYTES { request.respond(Response::from_string("Empty or oversized upload").with_status_code(StatusCode(413)))?; return Ok(()); }
        let final_path = unique_path(destination, &filename);
        let mut temp = final_path.clone(); temp.set_extension(format!("{ext}.part"));
        { let mut f = File::create(&temp)?; f.write_all(&body)?; f.sync_all()?; }
        fs::rename(temp, final_path)?;
        request.respond(Response::from_string("Uploaded to KLOVA Bookshelf"))?; return Ok(());
    }
    request.respond(Response::from_string("Not found").with_status_code(StatusCode(404)))?; Ok(())
}
fn decode(s: &str) -> String { let b=s.as_bytes(); let mut o=Vec::new(); let mut i=0; while i<b.len(){ if b[i]==b'%' && i+2<b.len(){ if let (Some(a),Some(c))=(hex(b[i+1]),hex(b[i+2])){o.push(a*16+c);i+=3;continue;} } o.push(b[i]);i+=1;} String::from_utf8_lossy(&o).into_owned() }
fn hex(b:u8)->Option<u8>{match b {b'0'..=b'9'=>Some(b-b'0'),b'a'..=b'f'=>Some(b-b'a'+10),b'A'..=b'F'=>Some(b-b'A'+10),_=>None}}
fn safe_name(s:&str)->String{s.rsplit('/').next().unwrap_or("").chars().map(|c|if c.is_ascii_alphanumeric()||matches!(c,'.'|'-'|'_'|' '| '(' | ')'){c}else{'_'}).collect::<String>().trim().trim_matches('.').to_owned()}
fn unique_path(dir:&Path,name:&str)->PathBuf{let p=dir.join(name);if !p.exists(){return p;}let stem=Path::new(name).file_stem().and_then(|s|s.to_str()).unwrap_or("book");let ext=Path::new(name).extension().and_then(|s|s.to_str()).unwrap_or("epub");for i in 1..10000{let c=dir.join(format!("{stem} ({i}).{ext}"));if !c.exists(){return c;}}dir.join(format!("{stem}-{}.{}",now(),ext))}
fn local_ip()->Option<String>{let s=UdpSocket::bind("0.0.0.0:0").ok()?;s.connect("192.0.2.1:80").ok()?;let ip=s.local_addr().ok()?.ip();if ip.is_unspecified()||ip.is_loopback(){None}else{Some(ip.to_string())}}
fn session_code()->String{let mut b=[0u8;4];if File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut b)).is_err(){b=(now() as u32).to_le_bytes();}format!("{:06}",u32::from_le_bytes(b)%1_000_000)}
fn now()->u64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()}
