#[macro_export]
macro_rules! bump {
    ($x:expr) => {{
        let v = $x;
        $crate::add_one(v)
    }};
}

pub fn add_one(v: usize) -> usize {
    v + 1
}

pub trait Dimension {
    fn slice(&self) -> &[usize];
}

impl Dimension for () {
    fn slice(&self) -> &[usize] {
        &[]
    }
}

impl Dimension for usize {
    fn slice(&self) -> &[usize] {
        unsafe { ::std::slice::from_raw_parts(self, 1) }
    }
}

// Intentionally unused to trigger `-Wunused` diagnostics.
fn remove_axis(value: &usize, axis: usize) {
    let tup = ();
    let mut it = tup.slice().iter();
    for (i, _) in value.slice().iter().enumerate() {
        if i == axis {
            continue;
        }
        it.next();
    }
}
