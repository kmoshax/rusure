/// `a=1&b=x` from a request URI.
pub struct Query(Vec<(String, String)>);

impl Query {
    pub fn parse(uri: &str) -> Self {
        let query = uri.split_once('?').map_or("", |(_, q)| q);
        Self(query.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect())
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    pub fn num(&self, key: &str) -> Option<f32> {
        self.get(key)?.parse().ok()
    }

    pub fn require(&self, key: &str) -> Result<f32, String> {
        self.num(key).ok_or_else(|| format!("{key}?"))
    }
}
