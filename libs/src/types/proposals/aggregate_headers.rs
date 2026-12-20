use std::fmt::Display;

use book::{ debug, csv_utils::{ CsvHeader, CsvWriter }, date_utils::Dttm };

use crate::types::{ headers::Header, util::Id };

#[derive(Debug, Clone)]
pub struct AggregateHeader {
   opened: Vec<Dttm>,
   ids: Vec<Id>
}

// ----- CONSTRUCTOR ---------------------------------------------------------

pub fn add_header_info(v: &[Header], debug: bool) -> AggregateHeader {
   debug!("add_header_info", debug);
   let (opened, ids) = v.iter().map(|h| (h.opened(), h.ix())).unzip();
   let ans = AggregateHeader { opened, ids };
   log!("AggegrateHeader is {}", format!("{ans:?}"));
   ans
}

impl AggregateHeader {
   pub fn opens(&self) -> Vec<Dttm> { self.opened.clone() }
}

impl CsvHeader for AggregateHeader {
   fn header(&self) -> String { "opened,ids".to_string() }
}
impl CsvWriter for AggregateHeader {
   fn ncols(&self) -> usize { 2 }
   fn as_csv(&self) -> String {
      fn list2str<T:Display>(v: &Vec<T>) -> String {
         v.iter().map(|s| format!("{s}")).collect::<Vec<_>>().join(";")
      }
      format!("{}", list2str(&self.ids))
   }
}
