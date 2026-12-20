/// utilities around pivot-computations or with sets of pivots

use chrono::TimeDelta;

use book::{
   debug,
   date_utils::Dttm,
   err_utils::ErrStr,
   string_utils::s
};

use crate::types::{ measurable::{ Measurable, size }, pivots::opens::Pivot };

const SECS_PER_DAY: f32 = 86_400.0;

pub type DurDate = (f32, Dttm);

/// Computes both 
/// * the weighted_day, which is the opening date of several open pivots
///   (broken apart into `dates` and `principal`); and,
/// * the duration from that `weighted_day` to now, the `close_date`.

pub fn weighted_days<M: Measurable>(dates: &[Dttm], principal: &[M],
                     close_date: &Dttm, debug: bool) -> ErrStr<DurDate> {
   debug!("weighted_days", debug);
   let total_size = size(principal);
   if total_size == 0.0 {
      log!("principal is zero???: {}", total_size);
      Err(s("Total principal size cannot be zero."))
   } else {
      let (start_date, days) = durations_on_dates(dates, debug)?;
      let wt: f32 = days
           .iter()
           .zip(principal.iter().map(Measurable::sz))
           .map(|(&d, sz)| d * sz)
           .sum();

      let wt_days = wt / total_size;
      let wt_secs = (wt_days * SECS_PER_DAY).round() as i64;

      let ave_dt = start_date + TimeDelta::seconds(wt_secs);
      let duration = (*close_date - ave_dt).num_seconds() as f32 / SECS_PER_DAY;

      log!("duration: {}", duration);
      log!("ave_dt: {}", ave_dt);
      Ok((duration, ave_dt))
   }
}

pub fn weighted_date(pivots: &[Pivot], close_date: &Dttm, debug: bool)
      -> ErrStr<DurDate> {
   let (dates, gains): (Vec<Dttm>, Vec<f32>) =
      pivots.into_iter()
            .map(|p| (p.opened(), p.sz() * 1.1))
            .unzip();
   weighted_days(&dates, &gains, close_date, debug)
}

type Rays<T> = (T, Vec<f32>);

fn durations_on_dates(dates: &[Dttm], debug: bool) -> ErrStr<Rays<Dttm>> {
   debug!("durations_on_dates", debug);
   let start_date =
      dates.iter().min().ok_or(s("No start date in empty list."))?;
   let start = start_date.clone();

   let values = dates
        .iter()
        .map(|&d|
            ((d - start).num_seconds().max(1) as f32) / SECS_PER_DAY)
        .collect();

   log!("start: {}", start);
   log!("values: {}", format!("{:?}", values));
   Ok((start, values))
}

// ------ TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use book::{ date_utils::{ parse_dttm, today }, list_utils::filter_map_or };
   use crate::types::assets::assets::sample_assets::btc_asset;

   fn dates() -> ErrStr<Vec<Dttm>> {
      let dates_strs = vec!["2025-05-06", "1976-07-04", "2026-07-14"];
      filter_map_or(parse_dttm, dates_strs)
   }

   #[test] fn fail_no_durations_no_dates() {
      let ans = durations_on_dates(&[], true);
      assert!(ans.is_err());
   }

   #[test] fn test_durations_on_dates() -> ErrStr<()> {
      let (start_date, durs) = durations_on_dates(&dates()?, true)?;
      assert!(start_date < today().into(),
              "start_date {start_date} is after {}", today());
      assert!(durs.iter().all(|d| *d > 0.0),
              "There are some negative durations in {durs:?}");
      Ok(())
   }

   #[test] fn fail_weighted_days() {
      let ans = weighted_days(&[], &[()], &Dttm::from(today()), true);
      assert!(ans.is_err());
   }

   #[test] fn test_weighted_days() -> ErrStr<()> {
      let assets =
         vec![btc_asset(1.0, 118000.0),
              btc_asset(0.5, 75237.0), btc_asset(0.75, 63234.1)];
      let (longer, opening_date) =
         weighted_days(&dates()?, &assets, &today().into(), true)?;
      assert!(opening_date < today().into(),
              "opening_date {opening_date} is not before today {}", today());
      assert!(longer > 0.0, "days_from_today {longer} is not positive");
      Ok(())
   }
}
