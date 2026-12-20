//! A tokio multi-thread runtime with `ZAlloc` as the global allocator: tasks allocate on one worker and
//! their data is dropped on another (spawned tasks migrate, and data crosses through channels).
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

#[test]
fn tasks_allocate_on_one_worker_and_drop_on_another() {
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(4).enable_all().build().unwrap();
    let workers_seen = Arc::new(std::sync::Mutex::new(std::collections::HashSet::new()));
    let checked = Arc::new(AtomicU64::new(0));
    rt.block_on(async {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<(Vec<u8>, String, Box<[u64; 8]>, std::thread::ThreadId)>(256);
        let consumer = {
            let checked = checked.clone();
            let seen = workers_seen.clone();
            tokio::spawn(async move {
                let mut cross = 0u64;
                while let Some((v, s, b, from)) = rx.recv().await {
                    assert!(v.iter().all(|&x| x == v[0]));
                    assert_eq!(s, format!("payload-{}-{}", v[0], v.len()));
                    assert!(b.iter().all(|&x| x == v.len() as u64));
                    if from != std::thread::current().id() {
                        cross += 1;
                    }
                    seen.lock().unwrap().insert(std::thread::current().id());
                    checked.fetch_add(1, Ordering::Relaxed);
                    drop((v, s, b));
                    if checked.load(Ordering::Relaxed) % 64 == 0 {
                        tokio::task::yield_now().await;
                    }
                }
                cross
            })
        };
        let mut producers = Vec::new();
        for p in 0..32u64 {
            let tx = tx.clone();
            producers.push(tokio::spawn(async move {
                for i in 0..2000u64 {
                    let len = 1 + ((i * 131 + p * 17) % 9000) as usize;
                    let v = vec![(i % 251) as u8; len];
                    let s = format!("payload-{}-{}", v[0], v.len());
                    let b = Box::new([len as u64; 8]);
                    // Some state that lives across an await point, so the task may resume elsewhere.
                    let scratch: Vec<String> = (0..4).map(|k| k.to_string()).collect();
                    if i % 16 == 0 {
                        tokio::task::yield_now().await;
                    }
                    assert_eq!(scratch.len(), 4);
                    tx.send((v, s, b, std::thread::current().id())).await.unwrap();
                }
            }));
        }
        drop(tx);
        for p in producers {
            p.await.unwrap();
        }
        let cross = consumer.await.unwrap();
        assert!(cross > 0, "expected some cross-thread drops");
    });
    assert_eq!(checked.load(Ordering::Relaxed), 32 * 2000);
    drop(rt);
}

#[test]
fn spawn_blocking_threads_come_and_go() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(16)
        .thread_keep_alive(std::time::Duration::from_millis(1))
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        for round in 0..20u64 {
            let hs: Vec<_> = (0..16u64)
                .map(|k| tokio::task::spawn_blocking(move || {
                    let v: Vec<String> = (0..500).map(|i| format!("{round}-{k}-{i}")).collect();
                    v
                }))
                .collect();
            for h in hs {
                let v = h.await.unwrap();
                assert_eq!(v.len(), 500);
            }
            tokio::time::sleep(std::time::Duration::from_millis(3)).await;
        }
    });
}
