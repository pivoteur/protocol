use std::collections::HashMap;

use book::{
   debug,
   csv_utils::{ CsvHeader, CsvWriter, list_csv },
   currency::usd::{ USD, mk_usd },
   date_utils::Dttm,
   err_utils::{ ErrStr, err_or },
   num_utils::parse_commaless
};

use super::{
   amounts::{ Amount, mk_amt },
   asset_types::{ AssetType, AssetType::*, kinderize }
};

use crate::types::{
   blockchains::Blockchain,
   measurable::{ Measurable, weight },
   proposals::prop_assets::{ PropAsset, mk_prop_asset },
   quotes::Quotes,
   tokens::coins::Coin,
   util::Token
};

// ----- ASSETS

#[derive(Debug, Clone)]
pub struct Asset {
   token: Token,
   blockchain: Blockchain,
   amount: Amount,
   quote: USD,
   kind: AssetType
}

impl Asset {
   pub fn is_virt(&self) -> bool { self.amount.is_virt() }
   pub fn blockchain(&self) -> Blockchain { self.blockchain.clone() }
   pub fn token(&self) -> Token { self.token.clone() }
   pub fn committed(&self, date: &Dttm) -> ErrStr<Coin> {
      self.kind.committed(&self, date)
   }
}

impl Measurable for Asset {
   fn sz(&self) -> f32 { self.amount.amount() }
   fn aug(&self) -> f32 { self.quote.amount() }
}

impl CsvWriter for Asset {
   fn ncols(&self) -> usize { 1 + 1 + self.amount.ncols() + 1 + 1}
   fn as_csv(&self) -> String {
      let qt = &self.quote;
      let total = mk_usd(qt.amount() * self.sz());
      format!("{},{},{},{},{}",
              self.token,self.blockchain,self.amount.as_csv(),qt,total)
   }
}
impl CsvHeader for Asset {
   fn header(&self) -> String {
      let hdrs = kinderize(&self.kind, &["", "_blockchain"]);
      let idx = self.kind.ix();
      format!("{},{},{},quote{idx},val{idx}",
              hdrs[0],hdrs[1],self.kind.headers())
   }
}

pub fn mk_asset(tkn: &str, blk: &Blockchain, amount: Amount, quote: USD, 
                knd: &AssetType) -> Asset {
   Asset { token: tkn.to_string(), 
           blockchain: blk.clone(),
           amount, quote, kind: knd.clone() }
}

pub fn parse_asset(a: AssetType, hdrs: &HashMap<String, usize>,
                   row: &Vec<String>) -> ErrStr<Asset> {
   let keys = a.keys();
   if let [tok, blk, amt, virt, qut] = keys.as_slice() {
      let token = &row[hdrs[tok]];
      let block0 = &row[hdrs[blk]];
      let block: Blockchain =
         err_or(block0.parse(),
                &format!("Blockchain '{block0}' not supported"))?;
      let amnt = parse_commaless(&row[hdrs[amt]])?;
      let vrt = if let Some(virt_key) = hdrs.get(virt) {
         parse_commaless(&row[*virt_key])
      } else { Ok( 0.0 ) }?;
      let quot: USD = row[hdrs[qut]].parse()?;
      let amount = mk_amt(amnt, vrt);
      Ok(mk_asset(token, &block, amount, quot, &a))
   } else {
      Err("bad pattern match in AssetType enum for keys()".to_string())
   }
}

// ---- Worker methods -------------------------------------------------------

// for recomputing virtual pivots

pub fn recompute_assets(quotes: &Quotes, from: &Asset, to: &Asset)
      -> ErrStr<Option<(Asset, Asset)>> {
   let t2 = &to.token;
   let q2 = quotes.lookup(t2)?;
   let a2 = to.amount.amount();
   let t1 = &from.token;
   let blk = &to.blockchain;
   let q1 = quotes.lookup(t1)?;
   let tvl_now = a2 * q2;
   let a1 = from.amount.amount();
   let new_from = tvl_now / q1;
   let new_assets = if new_from < a1 {
      Some((mk_asset(t1, blk, mk_amt(0.0, new_from), mk_usd(q1), &FROM),
            mk_asset(t2, blk, to.amount.clone(), mk_usd(q2), &TO)))
   } else {
      None
   };
   Ok(new_assets)
}

// condensces a set of assets to one representative (summed) asset

pub fn coalesce(v: &[Asset]) -> ErrStr<Asset> {
   if v.is_empty() { Err("No principal for proposal".to_string())
   } else { Ok(condense(v)) }
}

fn condense(v: &[Asset]) -> Asset {
   let amts: Vec<Amount> = v.into_iter().map(|a| a.amount.clone()).collect();
   let prince = v.first().unwrap();
   let new_quote = mk_usd(weight(&v));
   let amount = amts.into_iter().sum();
   mk_asset(&prince.token, &prince.blockchain, amount, new_quote, &FROM)
}

// makes a proposed trade from asset b to asset a

pub fn trade(q: &Quotes, from: &Asset, to: &Asset, debug: bool)
      -> ErrStr<Option<(PropAsset, PropAsset)>> {
   debug!("trade", debug);
   // with the quotes for the assets, ...
   let prim = &from.token;
   let prim_blk = &from.blockchain;
   let piv = &to.token;
   let piv_blk = &to.blockchain;
   let prim_qt = q.lookup(prim)?;
   let piv_qt = q.lookup(piv)?;
   let to_trade = to.sz();
   let target = gain_10_percent(from.sz());
   let computed = to_trade * piv_qt / prim_qt;
   Ok(if computed <= target {
      log!("No proposed trade as computed ({}) doesn't reach target ({})",
           computed, target);
      None
   } else {
      let from1 = mk_prop_asset(piv, piv_blk, &mk_usd(piv_qt), to_trade, FROM);
      let to1 = mk_prop_asset(prim, prim_blk, &mk_usd(prim_qt), computed, TO);
      let from2 = from1.clone();
      let tutu = to1.clone();
      log!("Proposed assets:\n{}", list_csv(&[from2, tutu], true));
      Some((from1, to1))
   })
}

pub fn gain_10_percent(a: f32) -> f32 { a * 1.1 }

// ---- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
pub mod sample_assets {
   use super::*;
   use crate::types::blockchains::Blockchain::AVALANCHE;
   const AVA: Blockchain = AVALANCHE;

   pub fn primary_asset(sym: &str, amt: f32, qt: f32) -> Asset {
      mk_asset(sym, &AVA, mk_amt(0.0, amt), mk_usd(qt), &FROM)
   }

   pub fn btc_asset(amt: f32, qt: f32) -> Asset {
      primary_asset("BTC", amt, qt)
   }

   pub fn pivot_asset(sym: &str, amt: f32, qt: f32) -> Asset {
      mk_asset(sym, &AVA, mk_amt(amt, 0.0), mk_usd(qt), &TO)
   }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use super::sample_assets::{ btc_asset, pivot_asset };
   use crate::types::quotes::sample_data::sample_btc_eth_quotes;
   use paste::paste;
   use book::create_testing;

   create_testing!("types::assets::assets");

   run!("coalesce", {
      let b1 = btc_asset(500.0, 63000.0);
      let b2 = btc_asset(300.0, 72500.0);
      let assets = vec![b1.clone(), b2.clone()];
      let ans = coalesce(&assets)?;
      println!("{}\n{}\n{}\n", b1.header(), b1.as_csv(), b2.as_csv());
      println!("...coalesces to:\n{}\n", ans.as_csv());
   });

   run!("recompute_assets", {
      let btc = btc_asset(1.0, 76000.0);
      let eth = pivot_asset("ETH", 76000.0 / 2700.0, 2700.0);
      let qts = sample_btc_eth_quotes();
      let ans = recompute_assets(&qts, &btc, &eth)?;
      if let Some((x1, y1)) = ans {
         println!("Recompute from\nBTC: {}\nto assets\n{}\n{}",
                  btc.as_csv(), x1.as_csv(), y1.as_csv());
      } else {
         panic!("Could not recompute virtual assets!\nBTC: {}", btc.as_csv());
      }
   });
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
pub mod test_utils {
   use super::Asset;
   use book::num::estimate::mk_estimate;

   pub fn assert_price(a: &Asset, est: f32) {
      let q1 = &a.quote;
      let qe1 = mk_estimate(q1.amount());
      let tok = &a.token;
      assert!(qe1.approximates(est), "{tok} price ({q1}) isn't ${est}");
   }
   pub fn assert_price_k(a: &Asset, est: f32) { assert_price(a, est * 1000.0); }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use super::{ sample_assets::*, test_utils::assert_price };
   use crate::types::quotes::sample_data::sample_btc_eth_quotes;

   #[test] fn fail_coalesce() {
      let ans = coalesce(&[]);
      assert!(ans.is_err());
   }

   #[test] fn test_coalesce_ok() {
      let ans = coalesce(&[btc_asset(500.0, 63000.2)]);
      assert!(ans.is_ok());
   }

   #[test] fn test_coalesce_quote() -> ErrStr<()> {
      let ans = coalesce(&[btc_asset(500.0, 63000.2)])?;
      assert_price(&ans, 63000.2);
      Ok(())
   }

   #[test] fn test_coalesce_amt() -> ErrStr<()> {
      let btcs = vec![btc_asset(500.0, 63000.2), btc_asset(300.0, 59000.1)];
      let ans = coalesce(&btcs)?;
      assert_eq!(800.0, ans.sz());
      Ok(())
   }

   #[test] fn fail_trade_no_avax_quote() {
      let qts = sample_btc_eth_quotes();
      let prim = primary_asset("AVAX", 500.0, 6.35);
      let piv = pivot_asset("UNDEAD", 1000000.0, 0.008);
      let tr = trade(&qts, &prim, &piv, true);
      assert!(tr.is_err());
   }

   #[test] fn test_no_trade() -> ErrStr<()> {
      let btc = btc_asset(1.0, 76000.0);
      let eth = pivot_asset("ETH", 76000.0 / 2700.0, 2700.0);
      let qts = sample_btc_eth_quotes();
      let ans = trade(&qts, &btc, &eth, true)?;
      assert!(ans.is_none(), "Trade succeeded? {ans:?}");
      Ok(())
   }

   #[test] fn test_pivot_trade() -> ErrStr<()> {
      let btc = btc_asset(1.0, 76000.0);
      let eth = pivot_asset("ETH", 76000.0 / 1700.0, 1700.0);
      let qts = sample_btc_eth_quotes();
      if let Some((e1, b1)) = trade(&qts, &btc, &eth, true)? {
         assert!(btc.sz() < b1.sz(),
                 "BTC amount did not increase from {} ({})", btc.sz(), b1.sz());
         assert_eq!(eth.sz(), e1.sz(), "ETH amount not equal in trade");
         Ok(())
      } else {
         Err(format!("Trade failed for\nBTC: {}\nETH: {}",
                     btc.as_csv(), eth.as_csv()))
      }
   }

   #[test] fn fail_recompute_assets_no_avax_quote() {
      let btc = btc_asset(1.0, 76000.0);
      let eth = pivot_asset("AVAX", 76000.0 / 6.35, 6.35);
      let qts = sample_btc_eth_quotes();
      let ans = recompute_assets(&qts, &btc, &eth);
      assert!(ans.is_err(), "Recompute succeeded? {ans:?}");
   }

   #[test] fn fail_recompute_assets_no_advantage() -> ErrStr<()> {
      let btc = btc_asset(1.0, 76000.0);
      let eth = pivot_asset("ETH", 76000.0 / 1700.0, 1700.0);
      let qts = sample_btc_eth_quotes();
      let ans = recompute_assets(&qts, &btc, &eth)?;
      assert!(ans.is_none(), "Recompute succeeded? {ans:?}");
      Ok(())
   }
}

