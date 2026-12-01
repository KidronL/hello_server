pub struct ThreadPool;
/// Create a new ThreadPool.
/// 
/// # Panics
/// 
/// The `new` function will panic if the size is zero.
impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        ThreadPool
    }

    pub fn execute<F>(&self, f: F) 
    where
        F: FnOnce() + Send + 'static,
        {
        }
}