use std::collections::BTreeMap;

use protocol::Category;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use worker::{Env, Error, Result};

use crate::ai;

const AT_ONCE: usize = 20;

#[derive(Serialize)]
pub struct Purchase<'a> {
    pub merchant: &'a str,
    pub description: &'a str,
    pub pounds: f64,
    /// Monzo's own category, which is coarser and often wrong.
    pub bank_category: &'a str,
}

#[derive(Deserialize)]
struct Decision {
    result: Answers,
}

#[derive(Deserialize)]
struct Answers {
    answers: BTreeMap<String, Choice>,
}

#[derive(Deserialize)]
struct Choice {
    choice: Category,
}

pub async fn sort(env: &Env, purchases: &[Purchase<'_>]) -> Result<Vec<Category>> {
    let mut sorted = Vec::with_capacity(purchases.len());
    for some in purchases.chunks(AT_ONCE) {
        let state: BTreeMap<String, &Purchase> =
            some.iter().enumerate().map(|(at, purchase)| (key(at), purchase)).collect();
        let questions: BTreeMap<&String, Value> = state.keys().map(|key| (key, question(key))).collect();
        let Decision { result } = ai::decide(env, &state, &questions).await?;
        for at in 0..some.len() {
            let answer = result.answers.get(&key(at));
            let Choice { choice } =
                answer.ok_or_else(|| Error::RustError("a purchase without an answer".into()))?;
            sorted.push(*choice);
        }
    }
    Ok(sorted)
}

fn key(at: usize) -> String {
    format!("purchase_{at}")
}

fn question(key: &str) -> Value {
    json!({
        "type": "choice",
        "instructions": format!("What did a student in England buy in `{key}`?"),
        "criteria": {
            "groceries": "Food and household goods from a supermarket or an Asian grocer, to use at home",
            "eating_out": "A meal, a takeaway or a drink from a restaurant, a pub or a delivery service",
            "meal_deal": "A cheap quick lunch: Subway, Greggs, McDonald's, or under £5 at a supermarket",
            "coffee": "Coffee or tea and a snack from a café such as Costa, Starbucks or Pret",
            "travel": "A trip away: trains and coaches between cities, flights, hotels, tours and tickets for sights",
            "subscriptions": "Software, AI, streaming, cloud storage or a phone plan",
            "transport": "Getting around town: buses, trams, taxis and Uber",
            "shopping": "Clothes, electronics, toiletries, gifts and other goods from a shop or online",
            "other": "Anything else: visas, insurance, fees, gym, health care, cash",
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_category() {
        let question = question(&key(0));
        let criteria = question["criteria"].as_object().unwrap();
        for name in criteria.keys() {
            assert!(serde_json::from_value::<Category>(name.as_str().into()).is_ok(), "{name}");
        }
        assert_eq!(criteria.len(), Category::Other as usize + 1);
    }

    #[test]
    fn documented_answer() {
        let answer = r#"{"result":{"answers":{"purchase_0":{"type":"choice","choice":"meal_deal",
            "probabilities":{"meal_deal":0.9,"coffee":0.1},"confidence":0.9}}},"state":"Completed"}"#;
        let Decision { result } = serde_json::from_str(answer).unwrap();
        assert_eq!(result.answers["purchase_0"].choice, Category::MealDeal);
    }
}
