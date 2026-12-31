use std::collections::HashMap;

use book::{
   csv_utils::{ CsvHeader, CsvWriter },
   date_utils::{ Dttm, parse_dttm, now },
   err_utils::ErrStr,
   parse_utils::parse_id,
   string_utils::s
};

use crate::types::util::Id;

// ----- HEADER

#[derive(Debug, Clone)]
pub struct Header {
   opened: Dttm,
   id: Id,
   close: Id,
   tx_id: String,
   updated: Option<Dttm>
}

impl Header {
   pub fn no_url(&self) -> bool { !self.tx_id.starts_with("https://") }
   pub fn opened(&self) -> Dttm { self.opened.clone() }
   pub fn closed(&self) -> bool { self.close > 0 }
   pub fn ix(&self) -> usize { self.id }
   pub fn is_updated(&self) -> bool {
      self.updated.and_then(|d| Some(d > self.opened)).unwrap_or(false)
   }
   pub fn update_to(&self, today: &Dttm) -> Header {
      Header { updated: Some(today.clone()), ..self.clone() }
   }
}

impl CsvWriter for Header {
   fn ncols(&self) -> usize { 5 }
   fn as_csv(&self) -> String {
      fn write_updated(h: &Header) -> String {
         match h.updated {
            None => "n/a".to_string(),
            Some(x) => format!("{x}")
         }
      }
      format!("{},{},{},{},{}", self.opened,self.id,self.close,self.tx_id,
              write_updated(&self))
   }
}
impl CsvHeader for Header {
   fn header(&self) -> String { "opened,open,close,tx_id,updated".to_string() }
}

pub fn new_hdr(id: Id, tx_id: &str) -> ErrStr<Header> {
   mk_hdr0(now(), id, 0, tx_id, None)
}

pub fn mk_hdr(opend: &str, id: Id, close: Id, tx_id: String,
          updated: Option<Dttm>) -> ErrStr<Header> {
   let opened = parse_dttm(opend)?;
   mk_hdr0(opened, id, close, &tx_id, updated)
}

fn mk_hdr0(opened: Dttm, id: Id, close: Id, tx: &str, updated: Option<Dttm>)
      -> ErrStr<Header> {
   Ok(Header { opened, id, close, tx_id: s(tx), updated })
}

pub fn parse_header(hdrs: &HashMap<String, usize>, row: &Vec<String>)
      -> ErrStr<Header> {
   let dt = &row[hdrs["opened"]];
   let opn = hdrs.get("open")
                 .or(hdrs.get("pivot"))
                 .ok_or("Can't find id for pivot".to_string())?;
   let id = parse_id(&row[*opn])?;
   let cls = hdrs.get("close")
                 .ok_or("Can't find close (id) for pivot".to_string())?;
   let closed = parse_id(&row[*cls])?;
   let updated = hdrs.get("updated").and_then(|ix| parse_dttm(&row[*ix]).ok());
   mk_hdr(dt, id, closed, row[hdrs["tx_id"]].clone(),updated)
}

pub fn next_close_id(hdrs: &Vec<Header>) -> Id {
   hdrs.iter().map(|h| h.close).max().unwrap_or(0) + 1
}

