use book::types::cat::monoid::Any;

#[derive(Debug, Clone, PartialEq)]
pub enum PivotKind { VIRTUAL, ACTUAL }

use PivotKind::*;

impl From<PivotKind> for Any {
   fn from(pk: PivotKind) -> Self { Any::from(pk == ACTUAL) }
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use book::types::cat::monoid::{ Monoid, mconcat };

   #[test] fn test_any_pivot_kind_actual() {
      let one_actual = vec![VIRTUAL, VIRTUAL, ACTUAL, VIRTUAL];
      let any_actual: Vec<Any> =
         one_actual.into_iter().map(Any::from).collect();
      let expected = Any::from(true);
      assert_eq!(expected, mconcat(&any_actual));
   }

   #[test] fn test_pivot_kind_no_actual() {
      let one_actual = vec![VIRTUAL, VIRTUAL, VIRTUAL, VIRTUAL];
      let any_actual: Vec<Any> =
         one_actual.into_iter().map(Any::from).collect();
      assert_eq!(Any::mempty(), mconcat(&any_actual));
   }
}
