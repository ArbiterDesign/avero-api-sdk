use std::collections::{HashSet, VecDeque};
use std::fmt;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::Error;
use crate::http::{ApiClient, Query};

/// A page of a [`Paginator`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Page<T> {
    pub page: u32,
    pub total_pages: u32,
    pub items: Vec<T>,
}

/// A paginated list. Pages are fetched as you call [`next`](Self::next).
pub struct Paginator<T> {
    api: ApiClient,
    path: String,
    key: &'static str,
    query: Query,
    ttl: u64,
    items: VecDeque<T>,
    seen: HashSet<String>,
    next_page: Option<u32>,
}

impl<T: DeserializeOwned> Paginator<T> {
    pub(crate) fn new(
        api: ApiClient,
        path: String,
        key: &'static str,
        query: Query,
        ttl: u64,
    ) -> Self {
        Self {
            api,
            path,
            key,
            query,
            ttl,
            items: VecDeque::new(),
            seen: HashSet::new(),
            next_page: Some(1),
        }
    }

    /// Get the next item, or `None` at the end of the list.
    pub async fn next(&mut self) -> Result<Option<T>, Error> {
        while self.items.is_empty() {
            let Some(number) = self.next_page else {
                return Ok(None);
            };
            let page = self.fetch(number).await?;
            // New matches push older ones onto the next page, so skip repeats
            let ids: Vec<_> = page.items.iter().map(item_id).collect();
            for (item, id) in page.items.into_iter().zip(&ids) {
                if !id.as_ref().is_some_and(|id| self.seen.contains(id)) {
                    self.items.push_back(serde_json::from_value(item)?);
                }
            }
            self.seen = ids.into_iter().flatten().collect();
            self.next_page = (number < page.total_pages).then_some(number + 1);
        }
        Ok(self.items.pop_front())
    }

    /// Get up to `count` items.
    pub async fn take(mut self, count: usize) -> Result<Vec<T>, Error> {
        let mut items = Vec::new();
        while items.len() < count {
            match self.next().await? {
                Some(item) => items.push(item),
                None => break,
            }
        }
        Ok(items)
    }

    /// Get a single page, starting at 1.
    pub async fn page(&self, page: u32) -> Result<Page<T>, Error> {
        let page = self.fetch(page).await?;
        Ok(Page {
            page: page.page,
            total_pages: page.total_pages,
            items: serde_json::from_value(Value::Array(page.items))?,
        })
    }

    async fn fetch(&self, page: u32) -> Result<Page<Value>, Error> {
        let mut query = self.query.clone();
        query.push(("page", Some(page.to_string())));
        let mut body: Value = self.api.get(self.path.as_str(), query, self.ttl).await?;
        Ok(Page {
            page: serde_json::from_value(body["page"].take())?,
            total_pages: serde_json::from_value(body["totalPages"].take())?,
            items: serde_json::from_value(body[self.key].take())?,
        })
    }
}

fn item_id(item: &Value) -> Option<String> {
    item["id"].as_str().map(str::to_owned)
}

impl<T> fmt::Debug for Paginator<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Paginator")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}
