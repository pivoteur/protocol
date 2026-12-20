use std::fs::File;
use clap::Parser;

use book::{
   parse_args_add_banner,
   cli_utils::generate_banner,
   csv_utils::as_tsv,
   err_utils::{ErrStr,err_or}
};

use libs::{
   fetchers::pivots::read_pivots,
   processors::pivots::closes::{
      process_old_close_pivots,
      new_close_pivots
   },
   types::{ aliases::aliases, pivots::opens::Pivot }
};

/// Converts the old close-pivot format to the current close pivot format,
/// 
/// convcls computes the 10% gains from the open pivot table.
#[derive(Debug, Parser)]
#[command(name = "convcls")]
#[command(version = "1.1.1")]
struct Args {
   /// Path to the open pivots table
   opens: String,

   /// Path to the close pivots table
   closes: String,

   /// Print debugging information
   #[arg(short, long)]
   debug: bool
}

pub fn runoff_with_args() -> ErrStr<()> {
   let args = parse_args_add_banner!(Args);
   let closes = &args.closes;
   let a = aliases();
   let debug = args.debug;
   let (opens, _mx_dt) = read_pivots(&args.opens, &a, debug)?;
   with_pivots(&opens, closes, debug)
}

fn with_pivots(opens: &[Pivot], closes: &str, debug: bool) -> ErrStr<()> {
   let close_file = err_or(File::open(closes),
              &format!("Cannot open old close pivot table: {closes}"))?;
   let mut close_rdr = process_old_close_pivots(&close_file)?;
   let closes = new_close_pivots(&opens, &mut close_rdr, debug)?;
   let table = as_tsv(&closes, true)?;
   println!("{table}");
   Ok(())
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use paste::paste;
   use book::create_testing;
   use libs::fetchers::pivots::sample_reader::read_sample_open_pivots;

   create_testing!("quizzes::quiz08::d_convcls");

   fn run_close_pivot_functional_test(opn: &str, name: &str, cls: &str)
         -> ErrStr<()> {
      fn file(f: &str) -> String { format!("data/sample_{f}_pivots.tsv") }
      let open_pivots = read_sample_open_pivots(&file(opn), name)?;
      with_pivots(&open_pivots, &file(cls), true)
   }

   run!("new_avax_undead_close_pivot_table", {
      run_close_pivot_functional_test("avax_undead_open", "avax-undead",
                                      "old_close_avax_undead")?;
   });

   run!("new_btc_usdc_close_pivot_table",
        " (the old close pivot table has no `vol`-column)", {
      run_close_pivot_functional_test("btc_usdc_open", "btc-usdc",
                                      "old_close_btc_usdc")?;
   });
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use libs::{
      fetchers::pivots::sample_reader::read_sample_open_pivots,
      types::{ gains::Gains, pivots::closes::OldClosePivotRow }
   };
   use book::{ file_utils::read_file, num::estimate::mk_estimate };

   #[test] fn test_old_close_pivots_ok() -> ErrStr<()> {
      let old_closes =
        read_file("data/sample_old_close_avax_undead_pivots.tsv")?;
      let closes = process_old_close_pivots(old_closes.as_bytes());
      assert!(closes.is_ok(), "Cannot parse old close pivots");
      Ok(())
   }

   #[test] fn test_old_close_pivots_deserialize() -> ErrStr<()> {
      let old_closes =
         read_file("data/sample_old_close_avax_undead_pivots.tsv")?;
      let mut closes = process_old_close_pivots(old_closes.as_bytes())?;
      let mut x = 0;
      for close in closes.deserialize::<OldClosePivotRow>() {
         x += 1;
         assert!(close.is_ok(), "Old close pivot {x} parse failed");
      }
      assert_eq!(4, x, "Should have 2 old close pivots");
      Ok(())
   }

   #[test] fn test_new_close_pivots() -> ErrStr<()> {
      let opens =
         read_sample_open_pivots("data/sample_avax_undead_open_pivots.tsv",
                                 "avax-undead")?;
      let old_closes =
         read_file("data/sample_old_close_avax_undead_pivots.tsv")?;
      let mut closes = process_old_close_pivots(old_closes.as_bytes())?;
      let new_closes = new_close_pivots(&opens, &mut closes, true)?;
      assert_eq!(4, new_closes.len(), "There should be 2 new close pivots");
      let gain_est = mk_estimate(3.85);
      gain_est.is(new_closes[0].gain())
   }
}
