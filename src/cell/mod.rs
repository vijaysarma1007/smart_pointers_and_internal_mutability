use std::{cell::UnsafeCell, fmt::Debug};

pub struct Cell<T> {
    value: UnsafeCell<T>,
}

//impl <T> !Sync for Cell<T> {}

unsafe impl<T> Sync for Cell<T> {}

impl<T> Cell<T> {
    pub fn new(value: T) -> Self {
        Cell {
            value: UnsafeCell::new(value),
        }
    }

    pub fn set(&self, value: T) {
        // SAFETY: we know no-one else is concurrently mutating self.value (because !sync)
        // SAFETY: we know we're not invalidating any references, because we never give nay out
        unsafe {
            *self.value.get() = value;
        }
    }

    pub fn get(&self) -> T
    where
        T: Copy,
    {
        //SAFETY: we know no-one else is modifying this value, since only this thread can mutate (because !sync), and it is executing this function instead.
        unsafe { *self.value.get() }
    }
}

#[cfg(test)]
mod test {
    use super::Cell;
    use std::sync::Arc;
    use std::thread;

    // below is the example of the bad code
    #[test]
    fn bad() {
        let x = Arc::new(Cell::new(0));
        let x1 = Arc::clone(&x);

        // below code will not work because unsafe well is implemented with !sync , hence the thread cannot be shared or synced between two threads
        let jh1 = thread::spawn(move || {
            for _ in 0..1_000_000 {
                let x = x1.get();
                x1.set(x + 1);
            }
        });

        let x2 = Arc::clone(&x);
        let jh2 = thread::spawn(move || {
            for _ in 0..1_000_000 {
                let x = x2.get();
                x2.set(x + 1);
            }
        });

        jh1.join().unwrap();
        jh2.join().unwrap();

        assert_eq!(x.get(), 2_000_000);
    }
}
