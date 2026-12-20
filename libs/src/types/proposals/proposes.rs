use book::{
   debug,
   csv_utils::{ CsvHeader, CsvWriter, list_csv },
   currency::usd::{ USD, mk_usd },
   date_utils::Dttm,
   err_utils::ErrStr,
   num::percentage::{ Percentage, mk_percentage },
   string_utils::{ plural, s }
};

use super::{
   aggregate_headers::{ AggregateHeader, add_header_info },
   prop_assets::{ PropAsset, pivot_amount0 }
};

use crate::types::{
   assets::{
      assets::{ Asset, coalesce, gain_10_percent },
      asset_types::AssetType::*
   },
   blockchains::Blockchain,
   gains::Gains,
   measurable::{ Measurable, weight, size },
   pivots::{
      opens::{ Pivot, headers, froms },
      utils::weighted_days
   },
   pools::{ Pool, mk_pool },
   quotes::Quotes,
   tokens::coins::Coin,
   util::Id
};

const DEBUGGING: bool = false;

// ----- CLOSE PIVOTS -------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Propose {
   header: AggregateHeader,
   close: Id,
   close_date: Dttm,
   principal: Vec<Asset>,
   pivot: Vec<PropAsset>,
   propose: PropAsset
}

impl Measurable for Propose {
   fn sz(&self) -> f32 { size(&self.principal) }
   fn aug(&self) -> f32 { weight(&self.principal) }
}

impl Gains for Propose {
   fn roi(&self) -> Percentage {
      let base = size(&self.principal);
      mk_percentage((self.propose.sz() - base) / base)
   }
   fn apr(&self) -> Percentage {
      match weighted_days(&self.header.opens(), &self.principal,
                          &self.close_date, DEBUGGING) {
         Ok((wt, _dayz)) => mk_percentage(self.roi().of(365.0 / wt)),
         Err(err) => panic!("Can't get an APR for proposal: {err}")
      }
   }
   fn gain(&self) -> f32 { self.propose.gain_for(self.sz()) }
   fn gain_usd(&self) -> USD { mk_usd(self.gain() * self.propose.aug()) }
}

impl Propose {
   pub fn blockchain(&self) -> Blockchain {
      if let Some(blk) =
            self.pivot.first().and_then(|q| Some(q.blockchain())) {
         blk
      } else {
         panic!("No blockchain for proposal!")
      }
   }

   pub fn pool(&self) -> Pool {
      if let Some(pool) = self.principal
          .first()
          .and_then(|q| 
             self.pivot
              .first()
              .and_then(|r| Some(mk_pool(&q.token(), &r.token())))) {
         pool
      } else {
         panic!("Missing principal or pivot (or both) asset from proposal")
      }
   }
   pub fn pivot_amount(&self) -> Coin {
      pivot_amount0(self.blockchain(), self.pool(),
                    &self.close_date, &self.pivot)
   }
}

impl CsvHeader for Propose {
   fn header(&self) -> String {
      let prince = self.principal.first()
            .unwrap_or_else(|| panic!("No principal assets for proposal"));
      let piv = self.pivot.first()
            .unwrap_or_else(|| panic!("No pivots for proposal"));
      let gain = "roi,apr,gain_usd";
      format!("{},close_id,close_date,{},gain_10_percent,{},{},{gain}",
              self.header.header(), prince.header(),
              piv.header(), self.propose.header())
   }
}

impl CsvWriter for Propose {
   fn ncols(&self) -> usize {
      let prince = self.principal.first()
            .unwrap_or_else(|| panic!("No principal for proposal"));
      let piv = self.pivot.first()
            .unwrap_or_else(|| panic!("No pivots for proposal"));
      self.header.ncols() + 2 + prince.ncols() + 1
            + piv.ncols() + self.propose.ncols() + 3
   }
   fn as_csv(&self) -> String {
      let (_, opnd) =
         weighted_days(&self.header.opens(), &self.principal,
                       &self.close_date, DEBUGGING)
            .unwrap_or_else(|err| panic!("No open date for proposal: {err}"));
      let prince = coalesce(&self.principal)
            .unwrap_or_else(|err| panic!("Cannot coalesce assets: {err}"));
      let pivs = &self.pivot;
      let piv = pivs.first().unwrap_or_else(|| panic!("No pivot for proposal"));
      let piv1 = piv.clone_with(weight(&pivs), size(&pivs), TO);
      format!("{},{},{},{},{},{},{},{},{},{},{}",
              opnd,
              self.header.as_csv(),
              self.close,
              self.close_date,
              prince.as_csv(),
              gain_10_percent(prince.sz()),
              piv1.as_csv(),
              self.propose.as_csv(),
              self.roi(), self.apr(), self.gain_usd())
   }
}

fn mk_prop(open_pivots: Vec<Pivot>, c: Id, d: &Dttm,
           pivot: Vec<PropAsset>, propose: PropAsset, debug: bool)
      -> (Propose, Id) {
   let header = add_header_info(&headers(&open_pivots), debug);
   let principal = froms(&open_pivots, debug);
   (Propose {
      header,
      close: c,
      close_date: d.clone(),
      principal,
      pivot,
      propose }, c+1)
}

pub fn propose(q: &Quotes)
      -> impl Fn((Vec<Pivot>, Id), bool) -> ErrStr<Option<(Propose, Id)>> {
   move |(pivots, c): (Vec<Pivot>, Id), debug: bool| {
      debug!("proposer", debug);
      let mut princes = Vec::new();
      let mut pivs = Vec::new();
      let mut res: Vec<PropAsset> = Vec::new();
      log!("Making a proposal from {}", plural(pivots.len(), "pivot"));
      for p in pivots {
         let props = p.trade(q, debug)?;
         let _ = props.and_then(|(frm, to)| {
            princes.push(p);
            pivs.push(frm);
            res.push(to);
            Some(1)
         });
      }
      if princes.is_empty() {
         log!("No proposal found for pivots");
         Ok(None)
      } else {
         if let Some(result) = res.first() {
            log!("Making a proposal for a trade");
            let price = result.aug();
            let amt = size(&res);
            let proposed = result.clone_with(price, amt, TO);
            let price_usd = mk_usd(price);
            let total = mk_usd(price * amt);
            let summer = format!("price {price_usd} (total {total})");
            log!("Closing amount {} at {}", amt, summer);
            let prop1 = proposed.clone();
            log!("Proposed\n{}", list_csv(&[prop1], true));
            log!("Principal\n{}", list_csv(&princes, true));
            let (prop, ix) =
               mk_prop(princes, c, &q.date, pivs, proposed, debug);
            log!("proposal #{}:\n{}", ix, list_csv(&[prop.clone()], true));
            Ok(Some((prop, ix)))
         } else {
            Err(s("No proposal to accumulate on flagged principal"))
         }
      }
   }
}

// ----- TESTS ------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod sample_proposal {
   use super::*;
   use crate::types::{
      assets::amounts::mk_amt,
      pivots::opens::test_data::mk_btc_usdc_piv,
      quotes::sample_data::sample_quotes_maker
   };

   pub fn setup_btc_usdc_proposal(amt: f32, prop_qt: f32)
         -> ErrStr<Option<(Propose, usize)>> {
      let piv = mk_btc_usdc_piv(78408.88,mk_amt(0.0, amt),0,"virtual_pivot")?;
      let quotes = sample_quotes_maker(&[("BTC", prop_qt)]);
      let max_id = 1;
      let proposer = propose(&quotes);
      proposer((vec![piv], max_id), true)
   }

   pub fn setup_btc_usdc_proposal_base() -> ErrStr<Option<(Propose, usize)>> {
      setup_btc_usdc_proposal(0.1, 65000.0)
   }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
pub mod functional_tests {
   use paste::paste;
   use super::*;
   use super::sample_proposal::setup_btc_usdc_proposal_base;
   use book::{ create_testing, csv_utils::enumerate_csv };

   create_testing!("types::proposals::proposes");

   run!("propose", {
      let (call, next_id) = setup_btc_usdc_proposal_base()?.unwrap();
      println!("call:\n{}\n\nnext_id: {next_id}",
               enumerate_csv(&[call], true));
   });
}

#[cfg(test)]
mod tests {
   use super::*;
   use super::sample_proposal::{
      setup_btc_usdc_proposal,
      setup_btc_usdc_proposal_base
   };

   #[test] fn test_propose_ok_no_call() -> ErrStr<()> {
      let proposal = setup_btc_usdc_proposal(500.0, 85000.0);
      assert!(proposal.is_ok());
      let call = proposal?;
      assert!(call.is_none());
      Ok(())
   }

   #[test] fn test_propose_ok_with_call() -> ErrStr<()> {
      let proposal = setup_btc_usdc_proposal_base();
      assert!(proposal.is_ok());
      if let Some((_call, next_id)) = proposal.clone()? {
         assert_eq!(2, next_id);
         Ok(())
      } else {
         Err(format!("Should have been a call: {proposal:?}"))
      }
   }

   #[test] fn test_propose_gain_usd() -> ErrStr<()> {
      let (proposal, _) = setup_btc_usdc_proposal_base()?.unwrap();
      assert_eq!(mk_usd(1340.0), proposal.gain_usd());
      Ok(())
   }
}

