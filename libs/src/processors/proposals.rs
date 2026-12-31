use book::{
   debug,
   csv_utils::list_csv,
   date_utils::Dttm,
   err_utils::ErrStr, 
   string_utils::plural,
   utils::get_env
};

use crate::{
   fetchers::{
      pivots::fetch_pivots,
      quotes::fetch_quotes,
      pool_names::fetch_pool_names
   },
   reports::{ Proposal, mk_proposal },
   types::{
      measurable::sort_descending,
      pivots::opens::{ Pivot, next_close_id, partition_on },
      pools::Pool,
      proposals::proposes::{ Propose, propose as propose_f },
      quotes::Quotes,
      util::Token
   }
};

// ---- Proposals -------------------------------------------------------

pub async fn process_pools(auth_name: &str, date: &Dttm, debug: bool)
      -> ErrStr<(Vec<Proposal>, Vec<Pool>)> {
   let auth = auth_name.to_uppercase();
   let root_url = get_env(&format!("{auth}_URL"))?;
   let pools = fetch_pool_names(&root_url).await?;
   process_pools0(&root_url, &pools, date, debug).await
}

async fn process_pools0(root_url: &str, pools: &[Pool],
                        date: &Dttm, debug: bool)
      -> ErrStr<(Vec<Proposal>, Vec<Pool>)> {
   debug!("process_pools0", debug);
   let quotes = fetch_quotes(date).await?;
   let a = &quotes.aliases;
   let proposer = mk_proposer_f(&quotes);
   let mut no_closes = Vec::new();
   let mut proposals = Vec::new();

   for pool in pools {
      log!("processing pivots in pool {}", pool);
      let (primary, _) = pool.as_tuple();
      let ((opens, closes), max_date) =
         fetch_pivots(root_url, pool, a, debug).await?;
      let ans =
         propose(&proposer, pool, &primary, opens, closes, &max_date, debug)?;
      if ans.is_empty() {
         log!("No close pivots for {}", pool);
         no_closes.push(pool.clone());
      } else {
         log!("{} for {}", plural(ans.len(), "close pivot call"), pool);
         proposals.extend(ans); 
      }
   }
   proposals.sort_by(sort_descending);
   log!("Proposals from {}:\n{}",
        plural(pools.len(), "pool"), list_csv(&proposals, true));
   log!("{} that do not have close-pivot calls",
        plural(no_closes.len(), "pool"));
   Ok((proposals, no_closes))
}

fn mk_proposer_f<'a>(q: &'a Quotes) -> ProposerF<'a> { Box::new(propose_f(q)) }

type ProposerF<'a> =
   Box<dyn Fn(Ixs<Pivot>, bool) -> ErrStr<Option<Ix<Propose>>> + 'a>;
type Ixs<A> = (Vec<A>, usize);
type Ix<A> = (A, usize);

fn propose(proposer: &ProposerF, pool: &Pool, prim: &Token,
           opens: Vec<Pivot>, closes: Vec<Pivot>,
           max_date: &Dttm, debug: bool) -> ErrStr<Vec<Proposal>> {
   let next_close = next_close_id(&closes);
   let len = &opens.len();
   let (lefts, rights) = partition_on(prim, opens);
   let (follow, mut props) =
      if let Some((prop, nxt)) = proposer((lefts, next_close), debug)? {
         (nxt, vec![mk_proposal(&pool, max_date, *len, prop)])
      } else {
         (next_close, Vec::new())
   };
   let _ = proposer((rights, follow), debug)?
      .and_then(|(prop, _)| {
         props.push(mk_proposal(&pool, max_date, *len, prop));
         Some(1)
      });
   Ok(props)
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
pub mod functional_tests {
   use super::*;
   use paste::paste;
   use book::{ create_testing, date_utils::yesterday, utils::now };
   use crate::reports::print_table;

   create_testing!("processors");

   run!("process_pools", {
      let yday = Dttm::from(yesterday());
      let (calls,nixen) = now(process_pools("pivot", &yday, true))?;
      let hdr = format!("Calls for {}:\n", yday);
      print_table(&hdr, &calls);
      let ps: Vec<String> = nixen.iter().map(Pool::pool_name).collect();
      println!("Pools with no calls:\n\n{}", ps.join("\t"));
   });
}

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod tests {
   use super::*;
   use crate::fetchers::{
      test_helpers::test_functions::marshall,
      pool_names::test_data::sample_pools
   };
   use book::date_utils::yesterday;

   #[tokio::test] async fn fail_process_pools() {
      let ans = process_pools("asdf", &yesterday().into(), true).await;
      assert!(ans.is_err());
   }

   #[tokio::test] async fn test_process_pools_ok() -> ErrStr<()> {
      let (root_url, _aliases) = marshall()?;
      let pools = sample_pools().await?;
      let ans =
         process_pools0(&root_url, &pools, &yesterday().into(), true).await;
      assert!(ans.is_ok());
      Ok(())
   }

   #[tokio::test] async fn test_process_pools_all_pools_considered()
         -> ErrStr<()> {
      let (root_url, _aliases) = marshall()?;
      let pools = sample_pools().await?;
      let (calls, neins) =
         process_pools0(&root_url, &pools, &yesterday().into(), true).await?;
      let npools = pools.len();
      let cnn = calls.len() + neins.len();
      assert!(cnn >= npools,
              "Number of pools: {npools}; calls and no-calls: {cnn}");
      Ok(())
   }
}
