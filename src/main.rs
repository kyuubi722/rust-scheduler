use serde::Deserialize;
use std::{collections::HashMap, thread, time::Duration};

#[derive(Deserialize)]
struct Job {
    name: String,
    url: String,
    method: String,
    every_hours: u64,
    #[serde(default)]
    headers: HashMap<String, String>,
    payload: Option<serde_json::Value>,
}

fn run(agent: &ureq::Agent, job: &Job) -> Result<u16, ureq::Error> {
    let res = if job.method == "GET" {
        let mut req = agent.get(&job.url);
        for (k, v) in &job.headers {
            req = req.header(k, v);
        }
        req.call()?
    } else {
        let mut req = agent.post(&job.url);
        for (k, v) in &job.headers {
            req = req.header(k, v);
        }
        match &job.payload {
            Some(p) => req.send_json(p)?,
            None => req.send_empty()?,
        }
    };
    Ok(res.status().as_u16())
}

fn main() {
    let jobs: Vec<Job> = serde_json::from_str(include_str!("jobs.json")).expect("invalid jobs.json");
    for job in &jobs {
        assert!(job.method == "GET" || job.method == "POST", "{}: method must be GET or POST", job.name);
        assert!(job.every_hours > 0, "{}: every_hours must be > 0", job.name);
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();

    let handles: Vec<_> = jobs
        .into_iter()
        .map(|job| {
            let agent = agent.clone();
            thread::spawn(move || loop {
                match run(&agent, &job) {
                    Ok(status) => println!("{}: {status}", job.name),
                    Err(e) => eprintln!("{}: failed: {e}", job.name),
                }
                thread::sleep(Duration::from_secs(job.every_hours * 3600));
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
