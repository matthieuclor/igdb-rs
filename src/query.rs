use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    fields: Vec<String>,
    exclude: Vec<String>,
    search: Option<String>,
    filter: Option<String>,
    sort: Option<(String, Order)>,
    limit: Option<u32>,
    offset: Option<u32>,
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fields<S: Into<String>>(mut self, fields: impl IntoIterator<Item = S>) -> Self {
        self.fields.extend(fields.into_iter().map(Into::into));
        self
    }

    pub fn exclude<S: Into<String>>(mut self, fields: impl IntoIterator<Item = S>) -> Self {
        self.exclude.extend(fields.into_iter().map(Into::into));
        self
    }

    pub fn search(mut self, text: impl Into<String>) -> Self {
        self.search = Some(text.into());
        self
    }

    pub fn filter(mut self, condition: impl Into<String>) -> Self {
        self.filter = Some(condition.into());
        self
    }

    pub fn sort(mut self, field: impl Into<String>, order: Order) -> Self {
        self.sort = Some((field.into(), order));
        self
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub(crate) fn count_body(&self) -> String {
        Self {
            search: self.search.clone(),
            filter: self.filter.clone(),
            ..Self::default()
        }
        .to_string()
    }
}

impl fmt::Display for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.fields.is_empty() {
            write!(f, "fields {};", self.fields.join(","))?;
        }
        if !self.exclude.is_empty() {
            write!(f, "exclude {};", self.exclude.join(","))?;
        }
        if let Some(search) = &self.search {
            write!(f, "search {};", quote(search))?;
        }
        if let Some(filter) = &self.filter {
            write!(f, "where {filter};")?;
        }
        if let Some((field, order)) = &self.sort {
            let order = match order {
                Order::Asc => "asc",
                Order::Desc => "desc",
            };
            write!(f, "sort {field} {order};")?;
        }
        if let Some(limit) = self.limit {
            write!(f, "limit {limit};")?;
        }
        if let Some(offset) = self.offset {
            write!(f, "offset {offset};")?;
        }
        Ok(())
    }
}

pub fn quote(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn list<T: fmt::Display>(values: impl IntoIterator<Item = T>) -> String {
    let values: Vec<String> = values.into_iter().map(|value| value.to_string()).collect();
    format!("({})", values.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_every_clause_in_order() {
        let query = Query::new()
            .fields(["name", "cover.image_id"])
            .exclude(["summary"])
            .search("zelda")
            .filter("platforms = (19)")
            .sort("total_rating_count", Order::Desc)
            .limit(50)
            .offset(100);

        assert_eq!(
            query.to_string(),
            "fields name,cover.image_id;exclude summary;search \"zelda\";where platforms = (19);sort total_rating_count desc;limit 50;offset 100;"
        );
    }

    #[test]
    fn an_empty_query_has_no_clause() {
        assert_eq!(Query::new().to_string(), "");
        assert_eq!(
            Query::new().sort("name", Order::Asc).to_string(),
            "sort name asc;"
        );
    }

    #[test]
    fn count_keeps_only_search_and_filter() {
        let query = Query::new()
            .fields(["name"])
            .search("mario")
            .filter("platforms = (19)")
            .limit(10);

        assert_eq!(
            query.count_body(),
            "search \"mario\";where platforms = (19);"
        );
    }

    #[test]
    fn quotes_and_escapes_strings() {
        assert_eq!(
            quote("Noah's \"Ark\" \\ 3D"),
            "\"Noah's \\\"Ark\\\" \\\\ 3D\""
        );
    }

    #[test]
    fn formats_lists() {
        assert_eq!(list([19, 4]), "(19,4)");
        assert_eq!(list(["doom", "tetris"].map(quote)), "(\"doom\",\"tetris\")");
    }
}
