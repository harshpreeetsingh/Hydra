use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io::{self, BufRead},
    net::SocketAddr,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
fn ask(host: SocketAddr, model: &str, prompt: &str) -> Result<String> {
    let v: Value = ureq::post(&format!("http://{host}/api/generate"))
        .timeout(Duration::from_secs(180))
        .send_json(
            json!({"model":model,"prompt":prompt,"stream":false,"options":{"num_predict":128}}),
        )?
        .into_json()?;
    ensure!(v["done"] == true, "incomplete model response");
    Ok(v["response"]
        .as_str()
        .ok_or(anyhow::anyhow!("missing response"))?
        .to_owned())
}
fn jobs(lines: impl Iterator<Item = io::Result<String>>) -> Result<VecDeque<(usize, String)>> {
    let mut q = VecDeque::new();
    for (i, l) in lines.enumerate() {
        let s = l?;
        ensure!(i < 4096 && s.len() <= 8192, "batch limit exceeded");
        if !s.trim().is_empty() {
            q.push_back((i, s))
        }
    }
    Ok(q)
}
fn run(a: &[String]) -> Result<()> {
    ensure!(
        (2..=17).contains(&a.len()),
        "pass model and 1–16 IP:port addresses"
    );
    let hosts = a[1..]
        .iter()
        .map(|h| h.parse::<SocketAddr>())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let queue = jobs(io::stdin().lock().lines())?;
    ensure!(!queue.is_empty(), "no prompts");
    let q = &Mutex::new(queue);
    let fail = &AtomicBool::new(false);
    std::thread::scope(|s| {
        for host in hosts {
            s.spawn(move || {
                loop {
                    let next = q.lock().unwrap().pop_front();
                    let Some((id, p)) = next else { break };
                    let t = Instant::now();
                    let mut result = match ask(host, &a[0], &p) {
                        Ok(answer) => json!({"answer":answer}),
                        Err(e) => {
                            fail.store(true, Ordering::Relaxed);
                            json!({"error":e.to_string()})
                        }
                    };
                    result["id"] = json!(id);
                    result["worker"] = json!(host);
                    result["ms"] = json!(t.elapsed().as_millis());
                    println!("{result}")
                }
            });
        }
    });
    ensure!(!fail.load(Ordering::Relaxed), "batch incomplete");
    Ok(())
}
#[test]
fn preserves_ids() {
    let q = jobs("\nabc\nxyz".as_bytes().lines()).unwrap();
    assert_eq!(q[0].0, 1);
    assert_eq!(q.len(), 2)
}

#[test]
fn limits() {
    assert!(jobs(std::iter::once(Ok("x".repeat(8193)))).is_err());
    assert!(jobs((0..4097).map(|_| Ok("x".into()))).is_err())
}
