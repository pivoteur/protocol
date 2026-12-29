use std::collections::HashSet;
use book::{ csv_utils::{ CsvHeader, CsvWriter }, string_utils::s };
use crate::types::{ pivots::kinds::{ PivotKind, PivotKind::* }, util::Token };

#[derive(Debug, Clone)]
pub struct AtRisk { assets: HashSet<Token> }

impl From<Vec<String>> for AtRisk {
   fn from(v: Vec<String>) -> AtRisk {
      let assets: HashSet<Token> = v.into_iter().collect();
      AtRisk { assets }
   }
}

impl AtRisk {
   pub fn pivot_kind(&self, asset: &str) -> PivotKind {
      if self.assets.contains(asset) { ACTUAL } else { VIRTUAL }
   }
}

impl CsvHeader for AtRisk {
   fn header(&self) -> String { s("at_risk_assets") }
}

impl CsvWriter for AtRisk {
   fn ncols(&self) -> usize { 1 }
   fn as_csv(&self) -> String {
      let assets: Vec<String> =
         self.assets.iter().map(String::to_string).collect();
      assets.join("\n")
   }
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use book::string_utils::words;

   fn sample_at_risk_assets() -> AtRisk { AtRisk::from(words("UNDEAD AVAX")) }

   #[test] fn test_at_risk_is_actual() {
      let at_risk_assets = sample_at_risk_assets();
      assert_eq!(ACTUAL, at_risk_assets.pivot_kind("UNDEAD"));
   }

   #[test] fn test_no_risk_is_virtual() {
      let at_risk_assets = sample_at_risk_assets();
      assert_eq!(VIRTUAL, at_risk_assets.pivot_kind("BTC"));
   }

   #[test] fn test_no_at_risk_assets_virtual() {
      let no_assets = AtRisk { assets: HashSet::new() };
      assert_eq!(VIRTUAL, no_assets.pivot_kind("AVAX"));
   }
}
