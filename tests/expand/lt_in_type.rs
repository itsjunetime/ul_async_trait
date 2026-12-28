// Disabled while async-trait sorts out https://github.com/dtolnay/async-trait/issues/294
/*
use core::marker::PhantomData;

struct WithLt<'a>(PhantomData<&'a ()>);

#[async_trait::async_trait]
trait AnotherOne {
    async fn another_one(a: &WithLt) -> WithLt;
}

#[ul_async_trait::async_trait]
impl<'a> AnotherOne for WithLt<'a> {
    async fn another_one(_a: &WithLt) -> WithLt {
        WithLt(PhantomData)
    }
}
*/

fn main() {}
