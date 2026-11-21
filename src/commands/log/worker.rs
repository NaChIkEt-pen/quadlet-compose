use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

pub async fn service_log_fetcher(service_name: &str) -> std::io::Result<()> {
    let service = format!("{service_name}.service");
    let mut child = Command::new("journalctl")
        .args(&["--user", "-u", &service, "-af"])
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;

    let stdout = child.stdout.take().expect("stdout was piped");
    let mut reader = BufReader::new(stdout).lines();

    while let Some(line) = reader.next_line().await? {
        println!("[{service_name}] {line}");
    }
    child.wait().await?;

    Ok(())
}
