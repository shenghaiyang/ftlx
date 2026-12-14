/// Ordered set of FTL variable names used by a pattern.
///
/// Keeps first-appearance order so generated signatures follow the FTL source and
/// term arguments can be mapped positionally.
#[derive(Clone, Default)]
pub(crate) struct Params(Vec<String>);

impl Params {
    pub(crate) fn insert(&mut self, name: &str) {
        if !self.0.iter().any(|param| param == name) {
            self.0.push(name.to_string());
        }
    }

    pub(crate) fn extend(&mut self, other: Self) {
        for name in other.0 {
            self.insert(&name);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|param| param == name)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &String> {
        self.0.iter()
    }
}
