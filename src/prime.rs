use num_bigint::BigUint;
use num_traits::{One, Zero};
use rand::Rng;

pub fn is_prime(n: u64) -> bool {          //判断质数函数
    if n < 2 {             //0和1不是质数
        return false;
    }
    if n == 2 || n == 3 {     //2和3是质数
        return true;
    }
    if n % 2 == 0 {           //偶数（除了2）都不是质数，4、6、8
        return false;
    }
    
    if n < 9 {            //5和7是质数
        return true;
    }
    
    miller_rabin(n, 20)      //大于等于9的奇数调用miller-rabin进行20轮测试
}

fn miller_rabin(n: u64, k: usize) -> bool {
    if n == 2 || n == 3 {     //2和3是质数
        return true;
    }
    if n < 2 || n % 2 == 0 {   //小于2或偶数（除2外）不是质数
        return false;
    }

    let mut d = n - 1;        //将 n-1（偶数） 分解为 2^r × d（奇数） 的形式
    let mut r = 0;
    while d % 2 == 0 {
        d /= 2;
        r += 1;
    }

    let n_big = BigUint::from(n);  //n转换为BigUint类型
    let one = BigUint::one();        //1也转换
    let n_minus_one = &n_big - &one;        //&使用引用

    'witness: for _ in 0..k {  //进行k轮测试
        let a = rand::thread_rng().gen_range(2..n - 1);  //[2,n-2]范围内随机选一个整数a
        let a_big = BigUint::from(a);     //转换为BigUint类型
        
        let mut x = mod_pow(&a_big, &BigUint::from(d), &n_big);  //x = a^d mod n
        
        if x == one || x == n_minus_one {       //根据费马小定理推论得若x=1或x=n-1，可能为质数，那么继续下一轮测试
            continue 'witness;
        }

        for _ in 0..r - 1 {           //从a^d到a^(n-1)需要平方r次，所以检查r-1个点
            x = mod_pow(&x, &BigUint::from(2u32), &n_big);  //x = x² mod n  调用mod_pow()

            if x == n_minus_one {          //出现n-1，则符合质数，继续下一轮测试
                continue 'witness;
            }                               //即满足a^(p-1) mod p=1 / a^d mod p=p-1 为质数
        }
        
        return false;                   //都不满足条件，不是质数
    }
    
    true
}

fn mod_pow(base: &BigUint, exp: &BigUint, modulus: &BigUint) -> BigUint {     //快速幂模运算
    let mut result = BigUint::one();            //初始化结果为1
    let mut base = base.clone();                        //底数（不断平方）
    let mut exp = exp.clone();                          //指数（不断右移）
    
    let zero = BigUint::zero();
    let two = BigUint::from(2u32);
    
    base = base % modulus;              //初始取模，防止底数过大，比如说25^100 mod 17 = (25 mod 17)^100 mod 17
    
    while exp > zero {
        if &exp % &two == BigUint::one() {       //指数二进制，若当前指数最后位为1，则累乘底数到结果
            result = (result * &base) % modulus;   //每一步都取模，让数字保持较小
        }
        exp = exp >> 1;             //指数右移一位
        base = (&base * &base) % modulus;       //这里是平方取模
    }
    
    result
}

pub fn next_prime(n: u64) -> u64 {
    if n < 2 {      //小于2的数直接返回2
        return 2;
    }
    
    if is_prime(n) {        //如果本身就是质数，那就返回它本身
        return n;
    }
    
    let mut candidate = if n % 2 == 0 { n + 1 } else { n + 2 }; //确保起始候选值为奇数
    
    loop {
        if is_prime(candidate) {        //开始循环查找下一个质数
            return candidate;
        }
        candidate += 2;         //跳过偶数，每次＋2
        if candidate < n {      //防止无限循环
            return n;
        }
    }
}

pub fn trial_division_small(n: u64) -> bool {       //试除法（用于小数据）
    if n < 2 {                      //0和1不是质数
        return false;
    }
    if n == 2 {                 //2是质数
        return true;
    }
    if n % 2 == 0 {         //除2以外的偶数都不是质数
        return false;
    }
    
    let limit = (n as f64).sqrt() as u64 + 1;       //确认检查范围只到根号n
    for i in (3..=limit).step_by(2) {       //然后逐个除以范围内奇数检查，是否能整除，如果可以就不是质数
        if n % i == 0 {
            return false;
        }
    }
    true
}

#[cfg(test)]        //测试函数
mod tests {
    use super::*;

    #[test]
    fn test_is_prime() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(is_prime(5));
        assert!(is_prime(97));
        assert!(!is_prime(100));
        assert!(is_prime(7919));
    }

    #[test]
    fn test_next_prime() {
        assert_eq!(next_prime(0), 2);
        assert_eq!(next_prime(2), 2);
        assert_eq!(next_prime(3), 3);
        assert_eq!(next_prime(4), 5);
        assert_eq!(next_prime(10), 11);
        assert_eq!(next_prime(100), 101);
    }
}
