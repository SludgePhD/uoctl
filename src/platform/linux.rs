//! Platform details for Linux and Android.

const MIPS_LIKE: bool = cfg!(any(
    target_arch = "mips",
    target_arch = "mips64",
    target_arch = "sparc",
    target_arch = "sparc64",
    target_arch = "powerpc",
    target_arch = "powerpc64",
    target_arch = "mips32r6",
    target_arch = "mips64r6",
));

pub(crate) const _IOC_SIZEBITS: u32 = match MIPS_LIKE {
    true => 13,
    false => 14,
};
pub(crate) const _IOC_NONE: u32 = match MIPS_LIKE {
    true => 1,
    false => 0,
};
pub(crate) const _IOC_READ: u32 = 2;
pub(crate) const _IOC_WRITE: u32 = match MIPS_LIKE {
    true => 4,
    false => 1,
};

const _IOC_NRBITS: u32 = 8;
const _IOC_TYPEBITS: u32 = 8;

const _IOC_NRSHIFT: u32 = 0;
const _IOC_TYPESHIFT: u32 = _IOC_NRSHIFT + _IOC_NRBITS;
const _IOC_SIZESHIFT: u32 = _IOC_TYPESHIFT + _IOC_TYPEBITS;
const _IOC_DIRSHIFT: u32 = _IOC_SIZESHIFT + _IOC_SIZEBITS;

/// The largest argument size that can be portably encoded.
pub(crate) const MAX_ARG_SIZE: usize = (1 << 13) - 1;

#[expect(non_snake_case)]
pub(crate) const fn _IOC(dir: u32, ty: u32, nr: u32, size: u32) -> u32 {
    dir << _IOC_DIRSHIFT | ty << _IOC_TYPESHIFT | nr << _IOC_NRSHIFT | size << _IOC_SIZESHIFT
}
