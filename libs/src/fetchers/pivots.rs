use book::{
   debug,
   date_utils::{ Dttm, parse_dttm },
   err_utils::ErrStr,
   file_utils::lines_from_file,
   list_utils::filter_map_or,
   string_utils::{ plural, s },
   table_utils::{ Table, cols, col},
   tuple_utils::{ Partition, fst }
};

use super::utils::fetch_lines;

use crate::{
   paths::{ open_pivot_path, pivot_pool_from_file },
   tables::index_table,
   types::{ aliases::Aliases, pivots::opens::{Pivot,parse_pivot}, pools::Pool }
};

// ----- PIVOTS -------------------------------------------------------

/// Fetch the pivots for pivot pool A+B; open pivots are reposed in git
pub async fn fetch_pivots(root_url: &str, pool: &Pool, a: &Aliases, debug: bool)
      -> ErrStr<(Partition<Pivot>, Dttm)> {
   let url = open_pivot_path(root_url, pool);
   let lines = fetch_lines(&url).await?;
   parse_pivots(pool, lines, a, debug)
}

pub fn parse_pivots(pool: &Pool, lines: Vec<String>, a: &Aliases, debug: bool)
      -> ErrStr<(Partition<Pivot>, Dttm)> {
   debug!("parse_pivots", debug);
   let table = index_table(lines)?;
   log!("{} pivot table", pool);
   log!("total fetched {}", plural(table.data.len(), "pivot"));
   let hdrs = a.enum_headers(cols(&table));

   let max_date = max_diem(&table, &pool, debug)?;
   let mut acts: Vec<Pivot> = Vec::new();
   let mut pass: Vec<Pivot> = Vec::new();

   for row in table.data {
      let piv = parse_pivot(&hdrs, &row)?;
      if piv.active() {
         acts.push(piv.clone());
      } else {
         pass.push(piv);
      }
   }
   log!("\t{}; {}", plural(acts.len(), "open pivot"),
        plural(pass.len(), "closed pivot"));
   Ok(((acts, pass), max_date.clone()))
}

fn max_diem<T>(table: &Table<T, String, String>, pool: &Pool, debug: bool)
      -> ErrStr<Dttm> {
   debug!("max_diem", debug);
   let opened = &s("opened");
   let date_strs =
      col(table, opened).ok_or(s("No 'opened' column for pivot table"))?;
   let date_refs: Vec<&str> = date_strs.iter().map(String::as_ref).collect();
   let dates = filter_map_or(parse_dttm, date_refs)?;
   let max_date = dates.iter()
                       .max()
                       .ok_or(format!("No max date for {pool} pivot pool"))?;
   log!("max_date: {}", max_date);
   Ok(max_date.clone())
}

pub type OpenPivotData = (Vec<Pivot>, Dttm);

/// Filter to only the open pivots for pivot pool A+B
pub async fn fetch_open_pivots(root_url: &str, pool: &Pool, a: &Aliases,
                               debug: bool) -> ErrStr<OpenPivotData> {
   let (part, max_date) = fetch_pivots(root_url, pool, a, debug).await?;
   Ok((fst(part), max_date))
}

pub fn read_pivots(file: &str, a: &Aliases, debug: bool)
      -> ErrStr<OpenPivotData> {
   let pool = pivot_pool_from_file(file)?;
   read_pivots1(file, &pool, a, debug)
}

fn read_pivots1(file: &str, pool: &Pool, a: &Aliases, debug: bool)
      -> ErrStr<OpenPivotData> {
   let lines = lines_from_file(file)?;
   let ((opn, cls), max_date) = parse_pivots(pool, lines, a, debug)?;
   let pivs: Vec<Pivot> = opn.into_iter().chain(cls).collect();
   Ok((pivs, max_date))
}

// ----- TESTS -------------------------------------------------------

#[cfg(not(tarpaulin_include))]
pub mod sample_reader {
   use super::*;
   use crate::types::{ aliases::aliases, pools::pool_from_str };

   pub fn read_sample_open_pivots(file: &str, pool: &str)
         -> ErrStr<Vec<Pivot>> {
      let p = pool_from_str(pool)?;
      let a = aliases();
      let (pivots, _dt) = read_pivots1(file, &p, &a, true)?;
      Ok(pivots)
   }
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use paste::paste;
   use book::{
      create_testing,
      list_utils::take,
      string_utils::plural,
      utils::now
   };
   use crate::{
      fetchers::test_helpers::test_functions::btc_eth_pivots,
      reports::print_tsv_table_d,
      types::{ aliases::aliases, pools::mk_pool }
   };

   create_testing!("fetchers::pivots");

   run!("fetch_pivots", {
      let ((opn, cls), mx) = now(btc_eth_pivots())?;
      print_tsv_table_d("Open pivots", &take(3, &opn), true);
      print_tsv_table_d("Close pivots", &take(3, &cls), true);
      println!("\nmax_date is {mx}\n");
   });

   run!("read_pivots", {
      let a = aliases();
      let samp = "data/sample_avax_undead_open_pivots.tsv";
      let path = format!("../quizzes/{samp}");
      let pool = mk_pool("avax", "undead");
      let (opens, max_dt) = read_pivots1(&path, &pool, &a, true)?;
      println!("I read {} from {samp}", plural(opens.len(), "sample pivot"));
      println!("max_date: {max_dt}");
   });
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use std::iter::once;
   use super::*;
   use crate::{
      fetchers::test_helpers::test_functions::btc_eth_pivots,
      tables::{c2t,csv2tsv},
      types::{aliases::aliases,pools::pool_from_str}
   };
   use book::{ csv_utils::CsvHeader, date_utils::tomorrow };

   #[tokio::test]
   async fn test_fetch_pivots_ok() -> ErrStr<()> {
      let mb_opns = btc_eth_pivots().await;
      assert!(mb_opns.is_ok());
      let ((opns, cls), mx) = mb_opns?;
      assert!(!opns.is_empty());
      assert!(!cls.is_empty());
      let tmr: Dttm = tomorrow().into();
      assert!(tmr > mx);
      Ok(())
   }

   fn pivots_to_tsv(pool: &str, opns: &Vec<Pivot>, cls: &Vec<Pivot>)
         -> ErrStr<Vec<String>> {
      let uno =
         opns.first().or(cls.first())
             .unwrap_or_else(|| panic!("{pool} does not have any pivots!"))
             .header();
      let hdr = c2t(&uno);
      let ops0: Vec<String> = opns.into_iter().map(csv2tsv).collect();
      let cls0: Vec<String> = cls.into_iter().map(csv2tsv).collect();
      Ok(once(hdr).chain(ops0.into_iter().chain(cls0.into_iter())).collect())
   }

   async fn btc_eth_pool_as_tsv() -> ErrStr<Vec<String>> {
      let ((opns, cls), _mx) = btc_eth_pivots().await?;
      pivots_to_tsv("BTC+ETH", &opns, &cls)
   }

   #[tokio::test]
   async fn test_pivots_as_tsv_ok() -> ErrStr<()> {
      let tsv = btc_eth_pool_as_tsv().await;
      assert!(tsv.is_ok());
      Ok(())
   }

   #[tokio::test]
   async fn test_reparse_pivots_ok() -> ErrStr<()> {
      let tsv = btc_eth_pool_as_tsv().await?;
      let a = aliases();
      let pool = pool_from_str("BTC+ETH")?;
      let ans = parse_pivots(&pool, tsv, &a, true);
      assert!(ans.is_ok());
      Ok(())
   }

   #[tokio::test]
   async fn test_reparse_pivots() -> ErrStr<()> {
      let tsv = btc_eth_pool_as_tsv().await?;
      let a = aliases();
      let pool = pool_from_str("btc-eth")?;
      let ((o,c),m) = parse_pivots(&pool, tsv, &a, true)?;
      let ((opns, cls), mx) = btc_eth_pivots().await?;
      assert_eq!(opns.len(), o.len());
      assert_eq!(cls.len(), c.len());
      assert_eq!(mx, m);
      Ok(())
   }
}
