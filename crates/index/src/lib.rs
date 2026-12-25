pub fn square(x: i32) -> i32 {
    x * x
}

fn is_hidden(attrs: u32) -> bool {
    (attrs & 0x2) != 0
}

fn set_hidden(attrs:  u32, hide: bool) -> u32 {
    if hide {
        attrs | 0x2
    } else {
        attrs & !0x2
    }
}

