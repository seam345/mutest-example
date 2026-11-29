pub(crate) mod  not_lib_one_two;

// I fail
pub(super) mod inside_not_lib_one{
    pub(crate) const HEY: u8 = 0x02;
}
