use crate::cache::PrimeCache;
use crate::prime::{is_prime, next_prime};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

pub struct WorkerPool {
    pub cache: PrimeCache,
    mining_threads: Arc<AtomicUsize>,
    search_threads: Arc<AtomicUsize>,
    active_requests: Arc<AtomicUsize>,
    shutdown: Arc<AtomicBool>,
    mining_position: Arc<AtomicU64>,
}

impl WorkerPool {
    pub fn new(cache: PrimeCache, initial_mining_threads: usize, initial_search_threads: usize) -> Arc<Self> {
        let pool = Arc::new(Self {
            cache,
            mining_threads: Arc::new(AtomicUsize::new(initial_mining_threads)),
            search_threads: Arc::new(AtomicUsize::new(initial_search_threads)),
            active_requests: Arc::new(AtomicUsize::new(0)),
            shutdown: Arc::new(AtomicBool::new(false)),
            mining_position: Arc::new(AtomicU64::new(1001)),
        });

        pool.start_mining_workers(initial_mining_threads);
        pool.start_load_balancer();
        
        pool
    }

    fn start_mining_workers(&self, count: usize) {
        for _ in 0..count {
            let cache = self.cache.clone();
            let shutdown = self.shutdown.clone();
            let position = self.mining_position.clone();
            
            thread::spawn(move || {
                while !shutdown.load(Ordering::Relaxed) {
                    let current = position.fetch_add(2, Ordering::SeqCst);
                    
                    if is_prime(current) {
                        cache.insert_prime(current);
                    } else {
                        cache.insert_composite(current);
                    }
                    
                    if current % 10000 == 0 {
                        thread::sleep(Duration::from_millis(1));
                    }
                }
            });
        }
    }

    fn start_load_balancer(self: &Arc<Self>) {
        let active_requests = self.active_requests.clone();
        let mining_threads = self.mining_threads.clone();
        let search_threads = self.search_threads.clone();
        let shutdown = self.shutdown.clone();
        
        thread::spawn(move || {
            while !shutdown.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(1));
                
                let requests = active_requests.load(Ordering::Relaxed);
                let current_mining = mining_threads.load(Ordering::Relaxed);
                let current_search = search_threads.load(Ordering::Relaxed);
                
                let total_threads = num_cpus::get();
                let reserved_for_system = 1;
                let available = total_threads.saturating_sub(reserved_for_system);
                
                let (new_search, new_mining) = if requests > 10 {
                    let search = (available * 3) / 4;
                    let mining = available.saturating_sub(search);
                    (search.max(2), mining.max(1))
                } else if requests > 5 {
                    let search = available / 2;
                    let mining = available.saturating_sub(search);
                    (search.max(2), mining.max(1))
                } else {
                    let mining = (available * 2) / 3;
                    let search = available.saturating_sub(mining);
                    (search.max(1), mining.max(2))
                };
                
                if new_search != current_search {
                    search_threads.store(new_search, Ordering::Relaxed);
                }
                if new_mining != current_mining {
                    mining_threads.store(new_mining, Ordering::Relaxed);
                }
            }
        });
    }

    pub fn check_prime(&self, n: u64) -> bool {
        self.active_requests.fetch_add(1, Ordering::SeqCst);
        
        let result = if let Some(cached) = self.cache.is_prime_cached(n) {
            cached
        } else {
            let is_p = is_prime(n);
            if is_p {
                self.cache.insert_prime(n);
            } else {
                self.cache.insert_composite(n);
            }
            is_p
        };
        
        self.active_requests.fetch_sub(1, Ordering::SeqCst);
        result
    }

    pub fn get_next_prime(&self, n: u64) -> u64 {
        self.active_requests.fetch_add(1, Ordering::SeqCst);
        
        let result = if let Some(cached) = self.cache.find_next_prime_in_cache(n) {
            cached
        } else {
            let prime = next_prime(n);
            self.cache.insert_prime(prime);
            prime
        };
        
        self.active_requests.fetch_sub(1, Ordering::SeqCst);
        result
    }

    pub fn get_stats(&self) -> WorkerStats {
        WorkerStats {
            cache_size: self.cache.get_cache_size(),
            max_computed: self.cache.get_max_computed(),
            mining_threads: self.mining_threads.load(Ordering::Relaxed),
            search_threads: self.search_threads.load(Ordering::Relaxed),
            active_requests: self.active_requests.load(Ordering::Relaxed),
        }
    }

    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WorkerStats {
    pub cache_size: usize,
    pub max_computed: u64,
    pub mining_threads: usize,
    pub search_threads: usize,
    pub active_requests: usize,
}

fn num_cpus() -> usize {
    num_cpus::get()
}

mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
    }
}
