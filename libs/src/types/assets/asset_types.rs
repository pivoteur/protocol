use book::{
   currency::usd::mk_usd,
   date_utils::Dttm,
   err_utils::ErrStr,
   string_utils::s
};
use crate::types::{ tokens::coins::{ Coin, mk_coin }, measurable::Measurable };
use super::assets::Asset;

#[derive(Debug, Clone, PartialEq)]
pub enum AssetType { FROM, TO }
use AssetType::*;

impl AssetType {
   pub fn keys(&self) -> Vec<String> {
      match self {
         FROM =>
            slice2vec(&["from","from_blockchain","amount1","virtual","quote1"]),
         TO => slice2vec(&["to","to_blockchain","net","blah!","quote2"])
      }
   }
   pub fn kind(&self) -> String { s(match self { FROM => "from", TO => "to" }) }
   pub fn headers(&self) -> String {
      s(if self == &FROM { "amount1,virtual" } else { "net,ersatz"})
   }
   pub fn ix(&self) -> usize { if self == &FROM { 1 } else { 2 } }

   pub fn committed(&self, asset: &Asset, dttm: &Dttm) -> ErrStr<Coin> {
      match &self {
         &FROM =>
            Err(s("Computing committed amount from a FROM asset!")),
         &TO => {
            let blockchain = asset.blockchain();
            let token = asset.token();
            let src = &(blockchain, token);
            Ok(mk_coin(src, asset.sz(), &mk_usd(asset.aug()), dttm))
         }
      }
   }
}

fn slice2vec(ss: &[&str]) -> Vec<String> {
   ss.into_iter().map(|s| s.to_string()).collect()
}

pub fn kinderize(k: &AssetType, s: &[&str]) -> Vec<String> {
   s.iter().map(|elt| format!("{}{elt}", k.kind())).collect()
}
