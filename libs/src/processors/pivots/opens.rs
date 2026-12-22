use std::collections::{ HashMap, HashSet };

use book::{ date_utils::Dttm, err_utils::ErrStr };
use crate::types::{
   blockchains::Blockchain,
   measurable::Measurable,
   pivots::opens::{ Pivot, pivot_assets },
   util::Id
};

pub fn extract_dates_amounts(open_pivots: &[Pivot])
      -> HashMap<usize, (Dttm, f32)> {
   let ans: HashMap<usize, (Dttm, f32)> =
      open_pivots.iter()
                 .map(|p| (p.index(), (p.opened(), p.sz() * 1.1)))
                 .collect();
   ans
}

pub fn filter_pivots(opens: &[Pivot], ids: &[Id]) -> Vec<Pivot> {
   let id_set: HashSet<Id> = ids.into_iter().cloned().collect();
   opens.iter().filter(|piv| id_set.contains(&piv.index())).cloned().collect()
}

pub fn committed(blk: &Blockchain, opens: &[Pivot], tok: &str) -> ErrStr<f32> {
   let assets = pivot_assets(opens)?;
   let mb_asset = assets.asset((blk.clone(), tok));
   mb_asset.and_then(|a| Some(a.sz())).ok_or(format!("No balance for {tok}"))
}                 

/*
pub fn open_new_pivots(tok: &str, committed: f32, amount: f32)
      -> ErrStr<Vec<Pivot>> {
   not_implemented!("open_new_pivots", tok, committed, amount)
}   
*/

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod test_samples {
   use std::collections::HashMap;
   use serde::Serialize;
   use super::{ filter_pivots, extract_dates_amounts };
   use book::{
      debug,
      csv_utils::as_csv,
      date_utils::Dttm,
      err_utils::ErrStr,
      string_utils::plural
   };
   use crate::{
      fetchers::pivots::parse_pivots,
      types::{
         aliases::aliases,
         measurable::Measurable,
         pivots::opens::{ Pivot, test_data::btc_eth_rows },
         pools::pool_from_str,
         util::Id
      }
   };

   pub fn fetch_pivots(tok: &str, ids: &[Id], debug: bool)
         -> ErrStr<Vec<Pivot>> {
      debug!("fetch_pivots", debug);
      let lines = btc_eth_rows();
      let pool = pool_from_str("btc-eth")?;
      let a = aliases();
      let ((opens, _closes), _dttm) = parse_pivots(&pool, lines, &a, true)?;
      let pivs = filter_pivots(&opens, ids);
      log!("fetched {} for {}", plural(pivs.len(), "pivot"), tok);
      Ok(pivs)
   }

   pub fn compute_dates_amounts(tok: &str, ids: &[Id], debug: bool)
         -> ErrStr<Vec<DateAmt>> {
      debug!("compute_dates_amounts", debug);
      let pivs = fetch_pivots(tok, ids, debug)?;
      let extr = extract_dates_amounts(&pivs);
      let ans = to_dt_amts(extr);
      ser!(format!("{tok} date-amounts:"), &ans);
      Ok(ans)
   }

   #[derive(Debug,Serialize)]
   pub struct DateAmt { days: usize, date: Dttm, amt: f32 }
   pub fn to_dt_amts(hm: HashMap<usize, (Dttm, f32)>) -> Vec<DateAmt> {
      hm.into_iter()
        .map(|(a, (b, c))| DateAmt { days: a, date: b, amt: c })
        .collect()
   }
   pub fn duration(dates_amts: &[DateAmt]) -> usize {
      dates_amts.iter().map(|da| da.days).sum()
   }
   impl Measurable for DateAmt {
      fn sz(&self) -> f32 { self.amt }
      fn aug(&self) -> f32 { 1.0 }
   }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use super::test_samples::{ compute_dates_amounts, fetch_pivots };
   use crate::{
      types::{
         blockchains::Blockchain::AVALANCHE,
         pivots::opens::test_data::{
            btc_eth_pivots, btc_committed, eth_committed,
            open_btc_ixn, open_eth_ixn
         }
      }
   };
   use paste::paste;
   use book::create_testing;

   create_testing!("processors::pivots");

   run!("committed", {
      let pivots = btc_eth_pivots()?;
      let btc_amt = committed(&AVALANCHE, &pivots, "btc")?;
      println!("BTC amount: {btc_amt} (should be {})", btc_committed());
      let eth_amt = committed(&AVALANCHE, &pivots, "eth")?;
      println!("ETH amount: {eth_amt} (should be {})", eth_committed());
   });

   // run!("open_new_pivots", open_new_pivots("btc", 0.14587, 0.5)?);

   run!("filter_pivots_btc", fetch_pivots("BTC", &open_btc_ixn(), true)?);
   run!("filter_pivots_eth", fetch_pivots("ETH", &open_eth_ixn(), true)?);
   run!("extract_dates_amts_btc",
        compute_dates_amounts("BTC", &open_btc_ixn(), true)?);
   run!("extract_dates_amts_eth",
        compute_dates_amounts("ETH", &open_eth_ixn(), true)?);
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use super::test_samples::{ compute_dates_amounts, duration };
   use crate::types::{
      blockchains::Blockchain::AVALANCHE,
      measurable::size,
      pivots::opens::test_data::{
         btc_eth_pivots, btc_committed, eth_committed,
         open_btc_ixn, open_eth_ixn
      }
   };
   use book::num::estimate::mk_estimate;

   #[test] fn test_btc_committed() -> ErrStr<()> {
      let pivots = btc_eth_pivots()?;
      let btc_amt = committed(&AVALANCHE, &pivots, "btc")?;
      btc_committed().is(btc_amt)
   }

   #[test] fn test_eth_committed() -> ErrStr<()> {
      let pivots = btc_eth_pivots()?;
      let eth_amt = committed(&AVALANCHE, &pivots, "eth")?;
      eth_committed().is(eth_amt)
   }

   #[test] fn test_filter_and_extract_dates_amounts_btc() -> ErrStr<()> {
      let dates_amts = compute_dates_amounts("btc", &open_btc_ixn(), true)?;
      assert_eq!(1, dates_amts.len());
      assert_eq!(52, duration(&dates_amts));
      mk_estimate(5.55).is(size(&dates_amts))
   }

   #[test] fn test_filter_and_extract_dates_amounts_eth() -> ErrStr<()> {
      let dates_amts = compute_dates_amounts("eth", &open_eth_ixn(), true)?;
      assert_eq!(3, dates_amts.len());
      assert_eq!(86, duration(&dates_amts));
      mk_estimate(0.028).is(size(&dates_amts))
   }
}
