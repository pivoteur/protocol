use clap::Parser;

use book::{
   debug,
   parse_args_add_banner,
   cli_utils::generate_banner,
   currency::usd::USD,
   csv_utils::{CsvWriter,CsvHeader},
   date_utils::Dttm,
   err_utils::ErrStr,
   file_utils::lines_from_file,
   list_utils::filter_map_or,
   string_utils::s
};

use libs::{
   collections::assets::from_coins,
   fetchers::{ quotes::fetch_quotes, pivots::parse_pivots},
   paths::pivot_pool_from_file,
   processors::virtuals::{ partition_virtual_pivots, recompute_pivot },
   reports::{total_line,print_tsv_table_d},
   types::{
      comps::Composition,
      measurable::{Measurable,tvl},
      pivots::opens::Pivot,
      pools::Pool,
      quotes::Quotes
   }
};

fn aggregate_virtual_pivots(virts: &[Pivot], quotes: &Quotes, pool: &Pool)
      -> ErrStr<Composition> {

// this function is only called if virts is not empty, so we could use
// dependent types here, but instead I leave this comment for the posterior
// debugger.

   let coins = filter_map_or(|p| p.committed(), virts.to_vec())?;
   let blk = coins.first().ok_or(s("Empty open pivots list"))?.blockchain();
   let asts = from_coins(&coins);
   asts.as_composition(&blk, pool, quotes)
}

fn tvls<T:Measurable>(rows: &[T]) -> USD { rows.iter().map(tvl).sum() }

async fn update_virtual_pivots(date: &Dttm, path: &str, debug: bool)
      -> ErrStr<()> {
   debug!("update_virtual_pivots", debug);
   let pool = pivot_pool_from_file(path)?;
   let quotes = fetch_quotes(&date).await?;
   let truz = &quotes.aliases;
   let rows = lines_from_file(path)?;
   let (pivots, _mx) = parse_pivots(&pool, rows, truz, debug)?;
   let (all_opns, cls) = pivots;
   let (virts, opns) = partition_virtual_pivots(all_opns);

   if debug {
      if !virts.is_empty() {
         let agg = aggregate_virtual_pivots(&virts, &quotes, &pool)?;
         report_on_assets(&[agg], &virts);
      } else {
         log!("Pivot pool {} has no virtual pivots.", pool);
      }
   }

   let comp = recompute_pivot(&quotes, debug);
   let new_virts: Vec<Pivot> =
      virts.into_iter().filter_map(|v| comp(v).ok()).collect();
   let mut new_opens: Vec<Pivot> = 
      opns.into_iter().chain(cls.into_iter()
                      .chain(new_virts.into_iter()))
                      .collect();
   new_opens.sort_by(|a,b| a.index().cmp(&b.index()));
   tabl(&format!("{pool} pivots"), &new_opens, 3, debug);
   Ok(())
}

fn report_on_assets(pools: &[Composition], virts: &[Pivot]) {

// this function is only called when debug-flag set

   tabl("Virtual Pivot Assets", pools, 3, true);
   tabl("Virtual pivots", virts, 3, true);
}

fn tabl<T:CsvWriter + CsvHeader + Measurable>
      (title: &str, rows: &[T], offset: usize, debug: bool) {
   let skip = if let Some(a_row) = rows.first() { a_row.ncols() } else {
      panic!("Portfolio has no pivot pools!")
   } - offset;
   print_tsv_table_d(title, rows, debug);
   if debug { total_line(skip, " ,total", &tvls(rows)); }
}

/// Computes assets committed to virtual pivots.
#[derive(Debug, Parser)]
#[command(name = "virtsz")]
#[command(version = "2.2.0")]
struct Args {
   /// date on which to compute assets committed to virtual pivots
   date: Dttm,

   /// path to pivot pool to analyze, e.g. data/pivots/open/raw/btc-eth.tsv
   path: String,

   /// prints debugging information
   #[arg(short, long)]
   debug: bool
}

pub async fn runoff_with_args() -> ErrStr<()> {
   let args = parse_args_add_banner!(Args);
   update_virtual_pivots(&args.date, &args.path, args.debug).await
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod test_data {
   use super::*;
   use libs::fetchers::test_helpers::test_functions::btc_eth_pivots;
   use book::tuple_utils::{ Partition, fst };

   pub async fn virts_n_opns() -> ErrStr<(Vec<Pivot>, Partition<Pivot>)> {
      let (pivots, _mx) = btc_eth_pivots().await?;
      let all_opns = fst(pivots);
      let (virts, opns) = partition_virtual_pivots(all_opns.clone());
      Ok((all_opns, (virts, opns)))
   }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use super::test_data::virts_n_opns;
   use paste::paste;
   use libs::{
      paths::paths_test_helpers::path_to_btc_eth_pivot_pool,
      types::pools::mk_pool
   };
   use book::{
      create_testing,
      date_utils::yesterday,
      utils::now
   };

   create_testing!("quiz07::b_virtual");

   run!("update_virtual_pivots", {
      let path = path_to_btc_eth_pivot_pool();
      let _ = now(update_virtual_pivots(&yesterday().into(), &path, true));
   });

   run!("aggregate_virtual_pivots", {
      let (_, (virts, _)) = now(virts_n_opns())?;
      assert!(!virts.is_empty());
      let yday = Dttm::from(yesterday());
      let qt = now(fetch_quotes(&yday))?;
      let pool = mk_pool("BTC", "ETH");
      let comp = aggregate_virtual_pivots(&virts, &qt, &pool)?;
      println!("The virtual assets for {pool} are:
{}", comp.as_csv());
   });
}

#[cfg(not(tarpaulin_include))]
#[cfg(test)]
mod tests {
   use super::*;
   use super::test_data::virts_n_opns;
   use book::num::estimate::mk_estimate;

   #[tokio::test] async fn test_partition_virtual_pivots() -> ErrStr<()> {
      let (all_opns, (virts, opns)) = virts_n_opns().await?;
      assert_eq!(all_opns.len(), virts.len() + opns.len());
      let tvlsz = tvls(&virts) + tvls(&opns);
      let est = mk_estimate(tvls(&all_opns).amount());
      est.is(tvlsz.amount())
   }
}
