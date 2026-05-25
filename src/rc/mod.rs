use crate::cell::Cell;
use std::marker::PhantomData;
use std::ptr::NonNull;

struct RcInner<T> {
    value: T,
    refcount: Cell<usize>,
}

pub struct RC<T> {
    inner: NonNull<RcInner<T>>,
    _marker: PhantomData<RcInner<T>>,
}

impl<T> RC<T> {
    pub fn new(v: T) -> Self {
        let inner = Box::new(RcInner {
            value: v,
            refcount: Cell::new(1),
        });

        /* SAFETY: Box does not give us a null pointer */
        RC {
            inner: unsafe { NonNull::new_unchecked(Box::into_raw(inner)) },
            _marker: PhantomData,
        }
    }
}

impl<T> Clone for RC<T> {
    fn clone(&self) -> Self {
        let inner = unsafe { self.inner.as_ref() };
        let c = inner.refcount.get();
        inner.refcount.set(c + 1);
        RC {
            inner: self.inner,
            _marker: PhantomData,
        }
    }
}

impl<T> std::ops::Deref for RC<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        /* SAFETY: self.inner is a box that is only deallocated when the last RC goes away
        WE have an RC, therefore the box has not been deallocated, so deref is fine.*/
        &unsafe { self.inner.as_ref() }.value
    }
}

impl<T> Drop for RC<T> {
    fn drop(&mut self) {
        let inner = unsafe { self.inner.as_ref() };
        let c = inner.refcount.get();
        if c == 1 {
            /* SAFETY: we are the only RC left, and we are being dropped.
            therefore, after us, there will be no RC's, and no references to T.*/
            drop(inner);
            let _ = unsafe { Box::from_raw(self.inner.as_ptr()) };
        } else {
            /* there are other RC' , so don't drop the Box! */
            inner.refcount.set(c - 1);
        }
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn bad() {}
}
