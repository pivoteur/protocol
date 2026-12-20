use book::{
   csv_utils::{ CsvHeader, CsvWriter },
   currency::usd::{ USD, mk_usd },
   date_utils::Dttm
};

use crate::types::{
   assets::asset_types::{ AssetType, AssetType::* },
   blockchains::Blockchain,
   measurable::{ Measurable, weight, size },
   pools::Pool,
   tokens::coins::{ Coin, mk_coin },
   util::Token
};

#[derive(Debug, Clone)]
pub struct PropAsset {
   token: Token,
   blockchain: Blockchain,
   close_price: USD,
   amount: f32,
   kind: AssetType
}

impl PropAsset {
   pub fn clone_with(&self, close: f32, amount: f32,
                     kind: AssetType) -> PropAsset {
      mk_prop_asset(&self.token, &self.blockchain, &mk_usd(close),
                    amount, kind)
   }
   pub fn blockchain(&self) -> Blockchain { self.blockchain.clone() }
   pub fn token(&self) -> Token { self.token.clone() }
   pub fn gain_for(&self, from: f32) -> f32 { self.amount - from }
}

impl CsvHeader for PropAsset {
   fn header(&self) -> String {
      let preface = match self.kind {
         FROM => "pivot",
         TO   => "proposed"
      };
      ["token","blockchain","close_price","amount"]
         .iter()
         .map(|elt| format!("{}_{}", preface, elt))
         .collect::<Vec<_>>()
         .join(",")
   }
}
impl CsvWriter for PropAsset {
   fn ncols(&self) -> usize { 2 }
   fn as_csv(&self) -> String {
      format!("{},{},{},{}",
              self.token, self.blockchain, self.close_price, self.amount)
   }
}

impl Measurable for PropAsset {
   fn sz(&self) -> f32 { self.amount }
   fn aug(&self) -> f32 { self.close_price.amount() }
}

pub fn mk_prop_asset(t: &str, b: &Blockchain, c: &USD, amount: f32, 
                     kind: AssetType) -> PropAsset {
   PropAsset { token: t.to_string(), blockchain: b.clone(),
               close_price: c.clone(), amount, kind }
}

pub fn pivot_amount0(blockchain: Blockchain, pool: Pool,
                 date: &Dttm, assets: &Vec<PropAsset>) -> Coin {
   let (_, piv) = pool.as_tuple();
   mk_coin(&(blockchain, piv), size(&assets), &mk_usd(weight(&assets)), &date)
}
