use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, OnceLock};

use crate::Result;

/// Storage shared by copies of the same Python instance. Constructors and
/// dataclass replacement allocate fresh slots. Cache state is not record data.
pub struct CachedProperty<T>(Arc<OnceLock<T>>);

impl<T> Default for CachedProperty<T> {
    fn default() -> Self {
        Self(Arc::new(OnceLock::new()))
    }
}

impl<T> Clone for CachedProperty<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T> CachedProperty<T> {
    pub fn get_or_try_init(&self, initialize: impl FnOnce() -> Result<T>) -> Result<&T> {
        if let Some(value) = self.0.get() {
            return Ok(value);
        }
        // Like cached_property, a failed call publishes nothing. Execute user
        // code outside a lock. Concurrent successful calls may race to publish.
        let value = initialize()?;
        Ok(self.0.get_or_init(|| value))
    }
}

impl<T> PartialEq for CachedProperty<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<T> Eq for CachedProperty<T> {}

impl<T> PartialOrd for CachedProperty<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for CachedProperty<T> {
    fn cmp(&self, _: &Self) -> Ordering {
        Ordering::Equal
    }
}

impl<T> Hash for CachedProperty<T> {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

/// A dictionary kept by an instance, with owned snapshots at ordinary dict ABIs.
pub struct CachedMap<K, V>(Arc<std::sync::Mutex<indexmap::IndexMap<K, Arc<V>>>>);

impl<K, V> Clone for CachedMap<K, V> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<K: Eq + Hash, V> CachedMap<K, V> {
    pub fn new(items: indexmap::IndexMap<K, V>) -> Self {
        Self(Arc::new(std::sync::Mutex::new(
            items
                .into_iter()
                .map(|(key, value)| (key, Arc::new(value)))
                .collect(),
        )))
    }

    fn items(&self) -> Result<std::sync::MutexGuard<'_, indexmap::IndexMap<K, Arc<V>>>> {
        self.0
            .lock()
            .map_err(|_| "cached dictionary lock poisoned".into())
    }

    pub fn insert(&self, key: K, value: V) -> Result<()> {
        self.insert_shared(key, Arc::new(value))
    }

    pub fn insert_shared(&self, key: K, value: Arc<V>) -> Result<()> {
        self.items()?.insert(key, value);
        Ok(())
    }

    pub fn get_shared(&self, key: &K) -> Result<Option<Arc<V>>> {
        Ok(self.items()?.get(key).cloned())
    }

    pub fn clear(&self) -> Result<()> {
        self.items()?.clear();
        Ok(())
    }

    pub fn len(&self) -> Result<usize> {
        Ok(self.items()?.len())
    }

    pub fn is_empty(&self) -> Result<bool> {
        Ok(self.items()?.is_empty())
    }

    pub fn contains_key(&self, key: &K) -> Result<bool> {
        Ok(self.items()?.contains_key(key))
    }
}

impl<K: Eq + Hash, V: Clone> CachedMap<K, V> {
    pub fn get(&self, key: &K) -> Result<Option<V>> {
        Ok(self.get_shared(key)?.as_deref().cloned())
    }

    pub fn remove(&self, key: &K) -> Result<Option<V>> {
        let removed = self.items()?.shift_remove(key);
        Ok(removed.map(Arc::unwrap_or_clone))
    }

    pub fn setdefault(&self, key: K, default: V) -> Result<V> {
        Ok((**self
            .items()?
            .entry(key)
            .or_insert_with(|| Arc::new(default)))
        .clone())
    }
}

impl<K: Eq + Hash + Clone, V: Clone> CachedMap<K, V> {
    pub fn snapshot(&self) -> Result<indexmap::IndexMap<K, V>> {
        Ok(self
            .items()?
            .iter()
            .map(|(key, value)| (key.clone(), (**value).clone()))
            .collect())
    }
}
