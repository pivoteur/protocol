use std::fmt::Display;

use book::{ csv_utils::{ CsvHeader, CsvWriter }, date_utils::Dttm };

use crate::types::{
   headers::Header,
   util::Id
};

#[derive(Debug, Clone)]
pub struct AggregateHeader {
   opened: Vec<Dttm>,
   ids: Vec<Id>,
}

// ----- CONSTRUCTOR ---------------------------------------------------------

pub fn add_header_info(v: &Vec<Header>) -> AggregateHeader {
   let mut opened = Vec::new();
   let mut ids = Vec::new();
   for h in v {
      opened.push(h.opened());
      ids.push(h.ix());
   }
   AggregateHeader { opened, ids }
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
