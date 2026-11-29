//! A facade crate: re-exports newer-type and announces traits for
//! `#[implement]` with it, without a dependency on `announce` of its own.
pub use newer_type;

newer_type::announce::define_repeater!(crate::__repeater);

pub struct Foo(pub u8);

/// A parameter typed `crate::Foo` (it must read `$crate::Foo` in the
/// trampoline).
#[newer_type::announce::announce(announce = ::newer_type::announce)]
pub trait UsesFoo {
    fn get(&self, b: crate::Foo) -> u8;
}

impl UsesFoo for u8 {
    fn get(&self, b: crate::Foo) -> u8 {
        *self + b.0
    }
}

mod inner {
    pub struct Local(pub u8);
}
use inner::Local;

/// A relative (leaked) type, resolved through the repeater `__repeater`.
#[newer_type::announce::announce(announce = ::newer_type::announce, repeater = crate::__repeater)]
pub trait MakesLocal {
    fn make(&self) -> Local;
}

impl MakesLocal for u8 {
    fn make(&self) -> Local {
        Local(*self)
    }
}

/// Announced twice: the announcements merge through the hidden runner
/// attribute, which is reached through `announce = ::newer_type::announce` as
/// well.
#[newer_type::announce::announce(announce = ::newer_type::announce)]
#[newer_type::announce::announce(announce = ::newer_type::announce, allow_std_prelude = true)]
pub trait Merged {
    fn label(&self) -> String;
}

impl Merged for u8 {
    fn label(&self) -> String {
        format!("u8:{}", self)
    }
}

pub fn local_value(l: &inner::Local) -> u8 {
    l.0
}

/// The facade itself depends on newer-type directly: `#[implement]` needs no
/// `newer_type = ..`.
#[newer_type::implement(UsesFoo)]
pub struct FacadeWrap(pub u8);
