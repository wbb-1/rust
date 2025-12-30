use dashmap::DashMap;
use parking_lot::RwLock;
use std::sync::Arc;
use std::collections::BTreeSet;

#[derive(Clone)]
pub struct PrimeCache {
    primes: Arc<RwLock<BTreeSet<u64>>>,
    lookup: Arc<DashMap<u64, bool>>,
    max_computed: Arc<RwLock<u64>>,
}

impl PrimeCache {
    pub fn new() -> Self {
        let mut primes = BTreeSet::new(); //有序书架
        let lookup = DashMap::new();  //索引卡
        
        let initial_primes = vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]; //预装小质数，避免冷启动
        for &p in &initial_primes {    //循环装载
            primes.insert(p);
            lookup.insert(p, true);
        }
        
        Self {          //包装成线程安全
            primes: Arc::new(RwLock::new(primes)), //加上读写锁
            lookup: Arc::new(lookup),
            max_computed: Arc::new(RwLock::new(47)),
        }
    }

    pub fn is_prime_cached(&self, n: u64) -> Option<bool> {
        self.lookup.get(&n).map(|v| *v)
    }  //快速查询，去索引查编号n,返回some(true)/None

    pub fn insert_prime(&self, n: u64) {   //插入新质数
        if self.lookup.contains_key(&n) {   //已有，则不继续存
            return;
        }
        
        self.primes.write().insert(n); //写入有序
        self.lookup.insert(n, true);            //写入索引
        
        let mut max = self.max_computed.write();
        if n > *max {         //更新最大计算值
            *max = n;
        }
    }

    pub fn insert_composite(&self, n: u64) {  //记住合数（非质数）
        if !self.lookup.contains_key(&n) {     //只更新lookup
            self.lookup.insert(n, false);
        }
    }

    pub fn find_next_prime_in_cache(&self, n: u64) -> Option<u64> {
        let primes = self.primes.read();  //获取读锁
        primes.range(n..).next().copied()            //在有序集合中寻找
    }

    pub fn get_max_computed(&self) -> u64 {
        *self.max_computed.read()
    }    //查看当前最大质数

    pub fn get_cache_size(&self) -> usize {
        self.primes.read().len()
    }     //统计primes的存储量

    pub fn get_all_primes_up_to(&self, limit: u64) -> Vec<u64> {              //获取范围内质数
        let primes = self.primes.read();
        primes.range(..=limit).copied().collect()         //小于等于limit
    }

    pub fn contains(&self, n: u64) -> bool {
        self.primes.read().contains(&n)
    }  //简单检查prime
}

impl Default for PrimeCache {      //让创建缓存更简单
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_operations() {
        let cache = PrimeCache::new();
        
        assert_eq!(cache.is_prime_cached(2), Some(true));
        assert_eq!(cache.is_prime_cached(3), Some(true));
        assert_eq!(cache.is_prime_cached(100), None);
        
        cache.insert_prime(101);
        assert_eq!(cache.is_prime_cached(101), Some(true));
        
        cache.insert_composite(100);
        assert_eq!(cache.is_prime_cached(100), Some(false));
    }

    #[test]
    fn test_find_next_prime() {
        let cache = PrimeCache::new();
        cache.insert_prime(101);
        cache.insert_prime(103);
        
        assert_eq!(cache.find_next_prime_in_cache(100), Some(101));
        assert_eq!(cache.find_next_prime_in_cache(101), Some(101));
        assert_eq!(cache.find_next_prime_in_cache(102), Some(103));
    }
}
