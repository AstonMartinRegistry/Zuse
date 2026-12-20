//! The allocation workloads that every benchmark binary runs, whatever its global allocator, and the
//! benchmark driver that prints `case,variant,median_ns,min_ns,iterations`.
//!
//! Each workload is deterministic and returns a checksum, so tests can check that every allocator computes
//! exactly the same result (see [`GOLDEN`]).

use crate::prng::Rng;
use std::collections::HashMap;
use std::hint::black_box;
use std::sync::mpsc::sync_channel;
use std::time::Instant;

/// (a) Many small `Vec`/`Box` blocks replaced in random order: a ring of 256 live blocks of 8 to 512 bytes.
pub fn churn(ops: usize, seed: u64) -> u64 {
    let mut rng = Rng::new(seed);
    let mut slots: Vec<Option<Vec<u8>>> = (0..256).map(|_| None).collect();
    let mut boxes: Vec<Option<Box<[u64; 4]>>> = (0..64).map(|_| None).collect();
    let mut sum = 0u64;
    for i in 0..ops {
        let r = rng.next_u64();
        if r & 7 == 0 {
            let j = (r >> 8) as usize % boxes.len();
            if let Some(b) = boxes[j].take() {
                sum = sum.wrapping_add(b[0] ^ b[3]);
            }
            boxes[j] = Some(Box::new([i as u64, r, r >> 3, r >> 7]));
        } else {
            let j = (r >> 8) as usize % slots.len();
            if let Some(v) = slots[j].take() {
                sum = sum.wrapping_add(v.len() as u64 * 131 + v[v.len() - 1] as u64);
            }
            let len = 8 + (r >> 20) as usize % 505;
            let mut v = vec![(r >> 40) as u8; len];
            v[len - 1] = i as u8;
            slots[j] = Some(black_box(v));
        }
    }
    for v in slots.into_iter().flatten() {
        sum = sum.wrapping_add(v.len() as u64);
    }
    sum
}

pub struct Node {
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
    pub value: u64,
}

pub fn build_tree(depth: u32, value: u64) -> Box<Node> {
    if depth == 0 {
        return Box::new(Node { left: None, right: None, value });
    }
    Box::new(Node {
        left: Some(build_tree(depth - 1, value.wrapping_mul(2))),
        right: Some(build_tree(depth - 1, value.wrapping_mul(2) + 1)),
        value,
    })
}

pub fn sum_tree(node: &Node) -> u64 {
    let mut s = node.value;
    if let Some(l) = &node.left {
        s = s.wrapping_add(sum_tree(l));
    }
    if let Some(r) = &node.right {
        s = s.wrapping_add(sum_tree(r));
    }
    s
}

/// (b) Building, summing and dropping a full binary tree of `Box` nodes, `rounds` times.
pub fn tree(depth: u32, rounds: usize) -> u64 {
    let mut sum = 0u64;
    for r in 0..rounds {
        let t = black_box(build_tree(depth, r as u64 + 1));
        sum = sum.wrapping_add(sum_tree(&t));
        drop(t);
    }
    sum
}

/// (c) Producer/consumer: one thread allocates small `Vec<u64>` messages, another frees them.
pub fn prodcon(messages: usize, seed: u64) -> u64 {
    let (tx, rx) = sync_channel::<Vec<u64>>(256);
    let producer = std::thread::spawn(move || {
        let mut rng = Rng::new(seed);
        for i in 0..messages {
            let len = 1 + rng.below(32) as usize;
            let mut v = Vec::with_capacity(len);
            for k in 0..len {
                v.push(i as u64 ^ k as u64);
            }
            tx.send(v).unwrap();
        }
    });
    let mut sum = 0u64;
    for v in rx {
        sum = sum.wrapping_add(v.iter().fold(v.len() as u64, |a, &x| a.wrapping_mul(31).wrapping_add(x)));
        drop(black_box(v));
    }
    producer.join().unwrap();
    sum
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// (d) String-heavy: format!, split, to_uppercase, join, and a word-count `HashMap<String, u32>`.
pub fn strings(lines: usize, seed: u64) -> u64 {
    const WORDS: [&str; 16] = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu",
        "nu", "xi", "omicron", "pi",
    ];
    let mut rng = Rng::new(seed);
    let mut counts: HashMap<String, u32> = HashMap::new();
    let mut sum = 0u64;
    for i in 0..lines {
        let n = 3 + rng.below(8) as usize;
        let mut line = String::new();
        for k in 0..n {
            if k > 0 {
                line.push(' ');
            }
            let w = WORDS[rng.below(16) as usize];
            line.push_str(&format!("{w}{}", rng.below(64)));
        }
        let upper: Vec<String> = line.split(' ').map(|w| w.to_uppercase()).collect();
        let joined = upper.join(",");
        sum = sum.wrapping_add(fnv(joined.as_bytes()) ^ i as u64);
        for w in line.split(' ') {
            *counts.entry(w.to_string()).or_insert(0) += 1;
        }
    }
    // Order-independent, so the hasher's random seed doesn't matter.
    for (k, v) in &counts {
        sum = sum.wrapping_add(fnv(k.as_bytes()).wrapping_mul(*v as u64));
    }
    sum
}

/// A unit of work handed from one worker to another, as a multi-threaded async runtime does when it moves a
/// task: a boxed closure (a "future") that owns a small buffer, plus the response it produced.
type Task = (Box<dyn FnOnce() -> u64 + Send>, Vec<u8>);

/// (e) Web-server-shaped (from `rust-tricks/alloc`), with boxed closures as migrating tasks: 2 workers each serve `requests / 2` requests. Per request: a read buffer of 4 to
/// 64 KiB (partly written, as a socket read would), 8 to 20 header `(String, String)` pairs, a parsed body
/// (`HashMap<String, Vec<u64>>`), a boxed closure capturing 64 to 512 B, and a 1 to 16 KiB response. The
/// closure and response are handed to the *other* worker in batches of 32 through a mutex-protected slot
/// (one lock per batch, so synchronization doesn't dominate), and the other worker runs and frees them:
/// cross-thread frees, like task migration between workers.
pub fn web_tasks(requests: usize, seed: u64) -> u64 {
    use std::sync::{Arc, Mutex};
    const BATCH: usize = 32;
    let inboxes: Arc<[Mutex<Vec<Vec<Task>>>; 2]> = Arc::new([Mutex::new(Vec::new()), Mutex::new(Vec::new())]);
    let worker = move |me: usize, inboxes: Arc<[Mutex<Vec<Vec<Task>>>; 2]>| {
        let mut rng = Rng::new(seed ^ (me as u64 + 1).wrapping_mul(0x9E37));
        let mut sum = 0u64;
        let mut batch: Vec<Task> = Vec::with_capacity(BATCH);
        let run = |tasks: Vec<Vec<Task>>| -> u64 {
            let mut s = 0u64;
            for b in tasks {
                for (f, resp) in b {
                    s = s.wrapping_add(f()).wrapping_add(resp.len() as u64 ^ resp[resp.len() / 2] as u64);
                }
            }
            s
        };
        for i in 0..requests / 2 {
            let cap = [4096, 8192, 16384, 32768, 65536][rng.below(5) as usize];
            let mut buf: Vec<u8> = Vec::with_capacity(cap);
            let req_len = rng.range(200, 2000.min(cap));
            buf.resize(req_len, (i as u8) | 1);
            let headers: Vec<(String, String)> = (0..rng.range(8, 20))
                .map(|h| (format!("x-header-{h}"), "v".repeat(rng.range(4, 60))))
                .collect();
            let mut body: HashMap<String, Vec<u64>> = HashMap::new();
            for k in 0..rng.range(4, 16) {
                body.insert(format!("field{k}"), (0..rng.range(1, 12) as u64).collect());
            }
            let captured: Vec<u8> = vec![buf[0]; rng.range(64, 512)];
            let fsum = body.values().map(|v| v.len() as u64).sum::<u64>() + headers.len() as u64;
            let task: Box<dyn FnOnce() -> u64 + Send> =
                Box::new(move || captured.iter().map(|&b| b as u64).sum::<u64>() ^ fsum);
            let resp_len = rng.range(1024, 16384);
            let mut resp = Vec::with_capacity(resp_len);
            resp.extend_from_slice(format!("HTTP/1.1 200 OK\r\ncontent-length: {resp_len}\r\n\r\n").as_bytes());
            resp.resize(resp_len, b'a' + (i % 26) as u8);
            sum = sum.wrapping_add(headers.iter().map(|(k, v)| (k.len() + v.len()) as u64).sum::<u64>());
            drop((buf, headers, body));
            batch.push((task, resp));
            if batch.len() == BATCH {
                let full = std::mem::replace(&mut batch, Vec::with_capacity(BATCH));
                inboxes[1 - me].lock().unwrap().push(full);
                let mine = std::mem::take(&mut *inboxes[me].lock().unwrap());
                sum = sum.wrapping_add(run(mine));
            }
        }
        inboxes[1 - me].lock().unwrap().push(batch);
        sum
    };
    let other = {
        let inboxes = inboxes.clone();
        std::thread::spawn(move || worker(1, inboxes))
    };
    let mut sum = worker(0, inboxes.clone());
    sum = sum.wrapping_add(other.join().unwrap());
    // Whatever is left in either inbox is run (and freed) here, in a fixed order.
    for inbox in inboxes.iter() {
        for b in std::mem::take(&mut *inbox.lock().unwrap()) {
            for (f, resp) in b {
                sum = sum.wrapping_add(f()).wrapping_add(resp.len() as u64 ^ resp[resp.len() / 2] as u64);
            }
        }
    }
    sum
}

/// `web_tasks` with `workers` threads (review addition): each worker serves `requests / workers` requests and
/// hands its closures and responses to the next worker in a ring, so every handoff is a cross-thread free.
pub fn web_tasks_n(requests: usize, seed: u64, workers: usize) -> u64 {
    use std::sync::{Arc, Mutex};
    const BATCH: usize = 32;
    let inboxes: Arc<Vec<Mutex<Vec<Vec<Task>>>>> = Arc::new((0..workers).map(|_| Mutex::new(Vec::new())).collect());
    let worker = move |me: usize, inboxes: Arc<Vec<Mutex<Vec<Vec<Task>>>>>| {
        let next = (me + 1) % workers;
        let mut rng = Rng::new(seed ^ (me as u64 + 1).wrapping_mul(0x9E37));
        let mut sum = 0u64;
        let mut batch: Vec<Task> = Vec::with_capacity(BATCH);
        let run = |tasks: Vec<Vec<Task>>| -> u64 {
            let mut s = 0u64;
            for b in tasks {
                for (f, resp) in b {
                    s = s.wrapping_add(f()).wrapping_add(resp.len() as u64 ^ resp[resp.len() / 2] as u64);
                }
            }
            s
        };
        for i in 0..requests / workers {
            let cap = [4096, 8192, 16384, 32768, 65536][rng.below(5) as usize];
            let mut buf: Vec<u8> = Vec::with_capacity(cap);
            let req_len = rng.range(200, 2000.min(cap));
            buf.resize(req_len, (i as u8) | 1);
            let headers: Vec<(String, String)> = (0..rng.range(8, 20))
                .map(|h| (format!("x-header-{h}"), "v".repeat(rng.range(4, 60))))
                .collect();
            let mut body: HashMap<String, Vec<u64>> = HashMap::new();
            for k in 0..rng.range(4, 16) {
                body.insert(format!("field{k}"), (0..rng.range(1, 12) as u64).collect());
            }
            let captured: Vec<u8> = vec![buf[0]; rng.range(64, 512)];
            let fsum = body.values().map(|v| v.len() as u64).sum::<u64>() + headers.len() as u64;
            let task: Box<dyn FnOnce() -> u64 + Send> =
                Box::new(move || captured.iter().map(|&b| b as u64).sum::<u64>() ^ fsum);
            let resp_len = rng.range(1024, 16384);
            let mut resp = Vec::with_capacity(resp_len);
            resp.extend_from_slice(format!("HTTP/1.1 200 OK\r\ncontent-length: {resp_len}\r\n\r\n").as_bytes());
            resp.resize(resp_len, b'a' + (i % 26) as u8);
            sum = sum.wrapping_add(headers.iter().map(|(k, v)| (k.len() + v.len()) as u64).sum::<u64>());
            drop((buf, headers, body));
            batch.push((task, resp));
            if batch.len() == BATCH {
                let full = std::mem::replace(&mut batch, Vec::with_capacity(BATCH));
                inboxes[next].lock().unwrap().push(full);
                let mine = std::mem::take(&mut *inboxes[me].lock().unwrap());
                sum = sum.wrapping_add(run(mine));
            }
        }
        inboxes[next].lock().unwrap().push(batch);
        sum
    };
    let handles: Vec<_> = (1..workers)
        .map(|me| {
            let inboxes = inboxes.clone();
            let w = worker.clone();
            std::thread::spawn(move || w(me, inboxes))
        })
        .collect();
    let mut sum = worker(0, inboxes.clone());
    for h in handles {
        sum = sum.wrapping_add(h.join().unwrap());
    }
    for inbox in inboxes.iter() {
        for b in std::mem::take(&mut *inbox.lock().unwrap()) {
            for (f, resp) in b {
                sum = sum.wrapping_add(f()).wrapping_add(resp.len() as u64 ^ resp[resp.len() / 2] as u64);
            }
        }
    }
    sum
}

// ---- Web-server-shaped workloads

/// Sizes 16 B to 64 KiB, four per doubling, drawn with Zipf weights 1/(rank+1): small buffers dominate, and
/// every size up to 64 KiB still shows up.
pub struct ZipfSizes {
    sizes: Vec<usize>,
    cumulative: Vec<u64>,
}

impl ZipfSizes {
    pub fn new() -> ZipfSizes {
        let sizes: Vec<usize> = (0..=48).map(|k| (16.0 * 2f64.powf(k as f64 / 4.0)) as usize).collect();
        let mut total = 0u64;
        let cumulative = (0..sizes.len())
            .map(|r| {
                total += (1_000_000.0 / (r as f64 + 1.0)) as u64;
                total
            })
            .collect();
        ZipfSizes { sizes, cumulative }
    }

    pub fn sample(&self, rng: &mut Rng) -> usize {
        let x = rng.below(*self.cumulative.last().unwrap());
        let i = self.cumulative.partition_point(|&c| c <= x);
        // Jitter inside the bucket so sizes aren't all exact class sizes.
        let s = self.sizes[i];
        s - rng.below((s / 8) as u64 + 1) as usize
    }
}

impl Default for ZipfSizes {
    fn default() -> Self {
        Self::new()
    }
}

/// Deterministic JSON documents of a few hundred bytes to ~8 KiB (users with tags), as request bodies.
#[cfg(feature = "bench")]
pub fn make_docs(count: usize, seed: u64) -> Vec<String> {
    use serde_json::{Value, json};
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|d| {
            let n = 1 + rng.below(40) as usize;
            let users: Vec<Value> = (0..n)
                .map(|u| {
                    let tags: Vec<Value> = (0..rng.below(6)).map(|t| Value::String(format!("tag{}", (t * 7 + u as u64) % 23))).collect();
                    json!({
                        "id": d * 1000 + u,
                        "name": format!("user-{d}-{u}"),
                        "email": format!("user{u}@example{d}.test"),
                        "score": rng.below(10_000) as f64 / 7.0,
                        "active": rng.below(2) == 0,
                        "tags": tags,
                    })
                })
                .collect();
            json!({ "request": d, "method": "POST", "path": format!("/api/v1/items/{d}"), "users": users }).to_string()
        })
        .collect()
}

/// One request: parse the body, build headers and a few response buffers (grown chunk by chunk, as a
/// `BytesMut`/hyper body would be), build and serialize a JSON response. Returns what is handed to the writer
/// thread, plus a checksum.
#[cfg(feature = "bench")]
fn handle(rng: &mut Rng, zipf: &ZipfSizes, doc: &str, i: usize) -> (WebItem, u64) {
    use serde_json::{Value, json};
    let v: Value = serde_json::from_str(doc).unwrap();
    let users = v["users"].as_array().unwrap();
    let names: Vec<String> = users.iter().map(|u| u["name"].as_str().unwrap().to_uppercase()).collect();
    let total: f64 = users.iter().map(|u| u["score"].as_f64().unwrap()).sum();
    let headers: Vec<(String, String)> = (0..8)
        .map(|k| (format!("x-header-{k}"), format!("value-{}-{}", i, rng.below(1000))))
        .collect();
    let nbufs = 1 + rng.below(3) as usize;
    let mut bufs = Vec::with_capacity(nbufs);
    let mut sum = 0u64;
    for _ in 0..nbufs {
        let len = zipf.sample(rng);
        let mut b: Vec<u8> = Vec::new();
        let chunk = [i as u8; 512];
        while b.len() < len {
            let take = (len - b.len()).min(512);
            b.extend_from_slice(&chunk[..take]);
        }
        sum = sum.wrapping_add(len as u64);
        bufs.push(b);
    }
    let resp = json!({
        "ok": true,
        "request": v["request"],
        "count": names.len(),
        "names": names,
        "total": (total * 100.0).round() / 100.0,
        "headers": headers.len(),
    })
    .to_string();
    sum = sum.wrapping_add(fnv(resp.as_bytes()));
    (WebItem { resp, bufs, headers }, sum)
}

#[cfg(feature = "bench")]
pub struct WebItem {
    pub resp: String,
    pub bufs: Vec<Vec<u8>>,
    pub headers: Vec<(String, String)>,
}

/// Single-threaded `serde_json` round trips: parse each document, change it, serialize it again.
#[cfg(feature = "bench")]
pub fn json(docs: &[String], rounds: usize) -> u64 {
    let mut sum = 0u64;
    for r in 0..rounds {
        for d in docs {
            let mut v: serde_json::Value = serde_json::from_str(d).unwrap();
            if let Some(us) = v["users"].as_array_mut() {
                for u in us.iter_mut() {
                    u["seen"] = serde_json::Value::from(r);
                }
            }
            let s = serde_json::to_string(&v).unwrap();
            sum = sum.wrapping_add(fnv(s.as_bytes()));
        }
    }
    sum
}

/// Two "workers" handle requests; each response (and its buffers and headers) is handed to the other
/// worker, which drops it, so most frees are cross-thread, as with tokio tasks that move between workers.
/// Handoff goes in batches of 64 through a mutex, so the allocator, not the channel, dominates. Each worker
/// also keeps a 512-entry session cache with random replacement (longer-lived strings).
#[cfg(feature = "bench")]
pub fn web(requests_per_worker: usize, docs: &[String], seed: u64) -> u64 {
    use std::sync::{Arc, Mutex};
    type Inbox = Arc<Mutex<Vec<Vec<WebItem>>>>;
    let inboxes: [Inbox; 2] = [Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new()))];
    let docs: Arc<Vec<String>> = Arc::new(docs.to_vec());
    let workers: Vec<_> = (0..2)
        .map(|w| {
            let mine = inboxes[w].clone();
            let theirs = inboxes[1 - w].clone();
            let docs = docs.clone();
            std::thread::spawn(move || {
                let mut rng = Rng::new(seed ^ (w as u64 + 1) * 0x9E37);
                let zipf = ZipfSizes::new();
                let mut cache: Vec<Option<String>> = (0..512).map(|_| None).collect();
                let mut batch: Vec<WebItem> = Vec::with_capacity(64);
                let mut sum = 0u64;
                for i in 0..requests_per_worker {
                    let (item, s) = handle(&mut rng, &zipf, &docs[i % docs.len()], i);
                    sum = sum.wrapping_add(s);
                    let slot = rng.below(512) as usize;
                    cache[slot] = Some(format!("session-{w}-{i}-{}", item.resp.len()));
                    batch.push(item);
                    if batch.len() == 64 {
                        let full = std::mem::replace(&mut batch, Vec::with_capacity(64));
                        theirs.lock().unwrap().push(full);
                        let incoming = std::mem::take(&mut *mine.lock().unwrap());
                        for b in incoming {
                            for it in b {
                                sum = sum.wrapping_add(it.headers.len() as u64);
                                drop(black_box(it));
                            }
                        }
                    }
                }
                theirs.lock().unwrap().push(batch);
                sum = sum.wrapping_add(cache.iter().flatten().count() as u64);
                sum
            })
        })
        .collect();
    let mut sum = 0u64;
    for h in workers {
        sum = sum.wrapping_add(h.join().unwrap());
    }
    for inbox in &inboxes {
        for b in std::mem::take(&mut *inbox.lock().unwrap()) {
            for it in b {
                sum = sum.wrapping_add(it.headers.len() as u64);
            }
        }
    }
    sum
}

/// Parameters of each workload.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub churn_ops: usize,
    pub tree_depth: u32,
    pub tree_rounds: usize,
    pub messages: usize,
    pub lines: usize,
    pub json_rounds: usize,
    pub web_requests: usize,
}

pub const FULL: Scale = Scale {
    churn_ops: 200_000,
    tree_depth: 16,
    tree_rounds: 4,
    messages: 200_000,
    lines: 20_000,
    json_rounds: 20,
    web_requests: 20_000,
};
pub const QUICK: Scale =
    Scale { churn_ops: 20_000, tree_depth: 12, tree_rounds: 2, messages: 20_000, lines: 2_000, json_rounds: 2, web_requests: 2_000 };
/// Small parameters for tests.
pub const TEST: Scale =
    Scale { churn_ops: 50_000, tree_depth: 10, tree_rounds: 3, messages: 30_000, lines: 3_000, json_rounds: 2, web_requests: 3_000 };

pub const SEED: u64 = 0x5EED_A110C;

/// The checksums of the four original workloads at [`TEST`] scale with [`SEED`], as `System` computes them
/// (same values as in `rust-tricks/alloc`).
pub const GOLDEN: [u64; 4] = [14558252881708542389, 10482687, 16302547138644932330, 2392387643738974741];

/// The checksums of the four original workloads at `s`.
pub fn checksums(s: Scale) -> [u64; 4] {
    [churn(s.churn_ops, SEED), tree(s.tree_depth, s.tree_rounds), prodcon(s.messages, SEED), strings(s.lines, SEED)]
}

/// The checksums of the web workloads at `s` (needs `--features bench`).
#[cfg(feature = "bench")]
pub fn web_checksums(s: Scale) -> [u64; 3] {
    let docs = make_docs(16, SEED);
    [json(&docs, s.json_rounds), web(s.web_requests, &docs, SEED), web_tasks(s.web_requests * 2, SEED)]
}

/// Resets the kernel's peak-RSS counter for this process (Linux `clear_refs` 5); false if unsupported.
pub fn reset_peak_rss() -> bool {
    std::fs::write("/proc/self/clear_refs", "5").is_ok()
}

/// Current resident set size in KiB (`VmRSS`), or 0 if unknown.
pub fn rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Peak resident set size in KiB since the last reset (`VmHWM`), or 0 if unknown.
pub fn peak_rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find(|l| l.starts_with("VmHWM:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Times `f` with one warmup run and `reps` timed runs, and prints
/// `case,variant,median_ns,min_ns,iterations,peak_rss_kb` (peak RSS over the warmup and timed runs).
pub fn time_case<R>(case: &str, variant: &str, reps: usize, mut f: impl FnMut() -> R) {
    reset_peak_rss();
    black_box(f());
    let mut ns: Vec<u128> = Vec::with_capacity(reps);
    for _ in 0..reps {
        let t = Instant::now();
        black_box(f());
        ns.push(t.elapsed().as_nanos());
    }
    ns.sort_unstable();
    println!("{case},{variant},{},{},{reps},{}", ns[reps / 2], ns[0], peak_rss_kb());
}

pub fn is_quick() -> bool {
    std::env::args().any(|a| a == "--quick")
}

/// The body of every global-allocator benchmark binary.
#[cfg(feature = "bench")]
pub fn bench_main(variant: &str) {
    let s = if is_quick() { QUICK } else { FULL };
    let reps = 11;
    let only: Option<String> = std::env::args().skip(1).find(|a| !a.starts_with("--"));
    let run = |name: &str| only.as_deref().is_none_or(|o| o == name);
    if run("churn") {
        time_case("churn", variant, reps, || churn(s.churn_ops, SEED));
    }
    if run("tree") {
        time_case("tree", variant, reps, || tree(s.tree_depth, s.tree_rounds));
    }
    if run("prodcon") {
        time_case("prodcon", variant, reps, || prodcon(s.messages, SEED));
    }
    if run("strings") {
        time_case("strings", variant, reps, || strings(s.lines, SEED));
    }
    let docs = make_docs(16, SEED);
    if run("json") {
        time_case("json", variant, reps, || json(&docs, s.json_rounds));
    }
    if run("web") {
        time_case("web", variant, reps, || web(s.web_requests, &docs, SEED));
    }
    if run("web_tasks") {
        time_case("web_tasks", variant, reps, || web_tasks(s.web_requests * 2, SEED));
    }
    // Review addition: the same work spread over 4 and 8 workers (only when asked for by name).
    for n in [4usize, 8] {
        let name = format!("web_tasks{n}");
        if only.as_deref() == Some(name.as_str()) {
            time_case(&name, variant, reps, || web_tasks_n(s.web_requests * 2, SEED, n));
        }
    }
}
