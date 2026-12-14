use std::collections::{ HashMap, HashSet };

use book::{ not_implemented, date_utils::Dttm, err_utils::ErrStr };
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

pub fn open_new_pivots(tok: &str, committed: f32, amount: f32)
      -> ErrStr<Vec<Pivot>> {
   not_implemented!("open_new_pivots", tok, committed, amount)
}   

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod test_samples {
   use std::collections::HashMap;
   use serde::Serialize;
   use super::{ filter_pivots, extract_dates_amounts };
   use book::{
      debug,
      csv_utils::{ as_csv, list_csv },
      date_utils::Dttm,
      err_utils::ErrStr
   };
   use crate::{
      fetchers::pivots::parse_pivots,
      types::{
         aliases::aliases,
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
      log!("{} open pivots:\n{}", tok, list_csv(&pivs, true));
      Ok(pivs)
   }

   pub fn compute_dates_amounts(tok: &str, ids: &[Id], debug: bool)
         -> ErrStr<Vec<DateAmt>> {
      debug!("compute_dates_amounts", debug);
      let pivs = fetch_pivots(tok, ids, debug)?;
      let extr = extract_dates_amounts(&pivs);
      let ans = to_dt_amts(extr);
      log!("{} date-amounts:\n{}", tok, as_csv(&ans, true)?);
      Ok(ans)
   }

   #[derive(Debug,Serialize)]
   pub struct DateAmt { days: usize, date: Dttm, amt: f32 }
   pub fn to_dt_amts(hm: HashMap<usize, (Dttm, f32)>) -> Vec<DateAmt> {
      hm.into_iter()
        .map(|(a, (b, c))| DateAmt { days: a, date: b, amt: c })
        .collect()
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
         pivots::opens::test_data::btc_eth_pivots
      }
   };
   use paste::paste;
   use book::create_testing;

   create_testing!("processors::pivots");

   run!("committed", {
      let pivots = btc_eth_pivots()?;
      let btc_amt = committed(&AVALANCHE, &pivots, "btc")?;
      println!("BTC amount: {btc_amt} (should be 0.14587)");
      let eth_amt = committed(&AVALANCHE, &pivots, "eth")?;
      println!("ETH amount: {eth_amt} (should be ~0.93)");
   });

   run!("open_new_pivots", open_new_pivots("btc", 0.14587, 0.5)?);

   run!("filter_pivots_btc", fetch_pivots("BTC", &[52], true)?);
   run!("filter_pivots_eth", fetch_pivots("ETH", &[28,17,41], true)?);
   run!("extract_dates_amts_btc", compute_dates_amounts("BTC", &[52], true)?);
   run!("extract_dates_amts_eth",
        compute_dates_amounts("ETH", &[28,17,41], true)?);
}

/*
#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use crate::types::{
      blockchains::Blockchain::AVALANCHE,
      pivots::opens::test_data::btc_eth_pivots
   };
   use book::num::estimates::mk_estimate;


}
*/
