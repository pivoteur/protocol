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
mod functional_tests {
   use super::*;
   use libs::types::{
      blockchains::Blockchain::AVALANCHE,
      pivots::opens::test_data::btc_eth_pivots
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
}
