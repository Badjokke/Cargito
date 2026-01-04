#[derive(Debug)]
pub struct Either<L, R> {
    pub left: Option<L>,
    pub right: Option<R>,
}

impl<L, R> Either<L, R> {
    pub fn Left(value: L) -> Self {
        Either {
            left: Some(value),
            right: None,
        }
    }

    pub fn Right(value: R) -> Self {
        Either {
            left: None,
            right: Some(value),
        }
    }
}
