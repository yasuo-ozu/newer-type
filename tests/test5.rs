use newer_type::{
    announce::{announce, define_repeater},
    implement,
};

define_repeater!(crate::__repeater);

mod m {
    type T = usize;
    #[allow(dead_code)]
    #[super::announce(repeater = crate::__repeater)]
    pub trait MyNewTrait {
        type MyType<'a>
        where
            Self: 'a;
        fn get<'a>(&'a self, a: T) -> Self::MyType<'a>;
    }
}

#[allow(unused)]
#[implement(m::MyNewTrait)]
struct MyWrapper(String);

impl m::MyNewTrait for String {
    type MyType<'a>
        = &'a str
    where
        Self: 'a;

    #[allow(unused)]
    fn get<'a>(&'a self, _a: usize) -> Self::MyType<'a> {
        todo!()
    }
}
