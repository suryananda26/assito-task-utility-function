use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::thread;
use std::time::{Duration, Instant};

/* 351. Debounce */
fn debounce<F>(mut func: F, delay_ms: u64) -> impl FnMut()
where
    F: FnMut(),
{
    let mut last_call: Option<Instant> = None;
    move || {
        let now = Instant::now();
        if let Some(last) = last_call {
            if now.duration_since(last).as_millis() < delay_ms as u128 {
                return;
            }
        }
        last_call = Some(now);
        func();
    }
}

/* 352. Throttle */
fn throttle<F>(mut func: F, limit_ms: u64) -> impl FnMut()
where
    F: FnMut(),
{
    let mut last_run = Instant::now() - Duration::from_millis(limit_ms);
    move || {
        if last_run.elapsed().as_millis() >= limit_ms as u128 {
            func();
            last_run = Instant::now();
        }
    }
}

/* 353. Memoize */
fn memoize<A, R, F>(func: F) -> impl FnMut(A) -> R
where
    A: Eq + Hash + Clone,
    R: Clone,
    F: Fn(A) -> R,
{
    let mut cache: HashMap<A, R> = HashMap::new();
    move |arg: A| {
        if let Some(v) = cache.get(&arg) {
            return v.clone();
        }
        let res = func(arg.clone());
        cache.insert(arg, res.clone());
        res
    }
}

/* 354. Sleep */
fn sleep(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

/* 355. Retry */
fn retry<F, T, E>(mut func: F, attempts: u32, delay_ms: u64) -> Option<T>
where
    F: FnMut() -> Result<T, E>,
{
    for _ in 0..attempts {
        if let Ok(v) = func() {
            return Some(v);
        }
        sleep(delay_ms);
    }
    None
}

/* 356. Timeout */
fn with_timeout<F, T>(func: F, timeout_ms: u64) -> Option<T>
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let res = func();
    if start.elapsed().as_millis() > timeout_ms as u128 {
        None
    } else {
        Some(res)
    }
}

/* 357. Deep Equal */
fn deep_equal<T: PartialEq>(a: &T, b: &T) -> bool {
    a == b
}

/* 358. Clone Object */
fn clone_object<T: Clone>(obj: &T) -> T {
    obj.clone()
}

/* 359. Merge Arrays */
fn merge_arrays<T: Eq + Hash + Clone>(arrays: Vec<Vec<T>>) -> Vec<T> {
    let mut set = HashSet::new();
    let mut result = Vec::new();
    for arr in arrays {
        for v in arr {
            if set.insert(v.clone()) {
                result.push(v);
            }
        }
    }
    result
}

/* 360. Chunk Array */
fn chunk<T: Clone>(arr: &[T], size: usize) -> Vec<Vec<T>> {
    arr.chunks(size).map(|c| c.to_vec()).collect()
}

/* 361. Once */
fn once<F>(mut func: F) -> impl FnMut()
where
    F: FnMut(),
{
    let mut called = false;
    move || {
        if !called {
            func();
            called = true;
        }
    }
}

/* 362. Compose */
fn compose(f: fn(i32) -> i32, g: fn(i32) -> i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| f(g(x)))
}

/* 363. Pipe */
fn pipe(f: fn(i32) -> i32, g: fn(i32) -> i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| g(f(x)))
}

/* 364. Curry */
fn curry(func: fn(i32, i32) -> i32) -> Box<dyn Fn(i32) -> Box<dyn Fn(i32) -> i32>> {
    Box::new(move |a| Box::new(move |b| func(a, b)))
}

/* 365. Partial */
fn partial(func: fn(i32, i32) -> i32, a: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |b| func(a, b))
}

/* 366. Bind */
fn bind(func: fn(i32, i32) -> i32, a: i32, b: i32) -> Box<dyn Fn() -> i32> {
    Box::new(move || func(a, b))
}

/* 367. Measure Time */
fn measure_time<F, T>(func: F) -> (T, u128)
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let res = func();
    (res, start.elapsed().as_millis())
}

/* 368. Benchmark */
fn benchmark<F>(mut func: F, iterations: u32) -> u128
where
    F: FnMut(),
{
    let start = Instant::now();
    for _ in 0..iterations {
        func();
    }
    start.elapsed().as_millis() / iterations as u128
}

/* 369. Counter */
fn create_counter(start: i32) -> impl FnMut() -> i32 {
    let mut v = start;
    move || {
        let curr = v;
        v += 1;
        curr
    }
}

/* 370. Range */
fn range(start: i32, end: i32, step: i32) -> Vec<i32> {
    let mut r = Vec::new();
    let mut i = start;
    while i <= end {
        r.push(i);
        i += step;
    }
    r
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let base = vec![1, 2, 3, 4, 5];

    println!("351 Debounce");
    let mut d = debounce(|| println!("Debounced"), 200);
    d(); d(); sleep(300); d();

    println!("\n352 Throttle");
    let mut t = throttle(|| println!("Throttled"), 200);
    t(); t(); sleep(300); t();

    println!("\n353 Memoize");
    let mut sq = memoize(|x| x * x);
    println!("{}", sq(base[2]));
    println!("{}", sq(base[2]));

    println!("\n354 Sleep");
    sleep(100);
    println!("Slept");

    println!("\n355 Retry");
    let mut tries = 0;
    println!("{:?}", retry(|| {
        tries += 1;
        if tries < 2 { Err(()) } else { Ok("Success") }
    }, 3, 100));

    println!("\n356 Timeout");
    println!("{:?}", with_timeout(|| sleep(50), 100));

    println!("\n357 Deep Equal");
    println!("{}", deep_equal(&base, &base));

    println!("\n358 Clone");
    println!("{:?}", clone_object(&base));

    println!("\n359 Merge");
    println!("{:?}", merge_arrays(vec![base.clone(), vec![3, 6]]));

    println!("\n360 Chunk");
    println!("{:?}", chunk(&base, 2));

    println!("\n361 Once");
    let mut o = once(|| println!("Once called"));
    o(); o();

    println!("\n362 Compose");
    println!("{}", compose(|x| x + 1, |x| x * 2)(5));

    println!("\n363 Pipe");
    println!("{}", pipe(|x| x + 1, |x| x * 2)(5));

    println!("\n364 Curry");
    println!("{}", curry(add)(2)(3));

    println!("\n365 Partial");
    println!("{}", partial(add, 5)(3));

    println!("\n366 Bind");
    println!("{}", bind(add, 4, 6)());

    println!("\n367 Measure Time");
    let (_, t) = measure_time(|| sleep(100));
    println!("{} ms", t);

    println!("\n368 Benchmark");
    println!("{} ms", benchmark(|| {}, 1000));

    println!("\n369 Counter");
    let mut c = create_counter(0);
    println!("{}", c());
    println!("{}", c());

    println!("\n370 Range");
    println!("{:?}", range(1, 5, 1));
}
