#![forbid(unsafe_code)]
//! SigmaOS-arbitrum: Arbitrum L2 blockchain model.
//!
//! Real implementation: chains, transactions, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chain {
    pub id: String,
    pub name: String,
    pub rpc_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: String,
    pub chain_id: String,
    pub from: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArbitrumError {
    EmptyChainName,
    DuplicateChain(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for ArbitrumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyChainName => write!(f, "chain name must not be empty"),
            Self::DuplicateChain(id) => write!(f, "duplicate chain {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for ArbitrumError {}

pub struct Arbitrum {
    pub name: String,
    chains: BTreeMap<String, Chain>,
    transactions: BTreeMap<String, Transaction>,
}

impl Arbitrum {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            chains: BTreeMap::new(),
            transactions: BTreeMap::new(),
        }
    }

    pub fn add_chain(&mut self, c: Chain) -> Result<(), ArbitrumError> {
        if c.name.trim().is_empty() {
            return Err(ArbitrumError::EmptyChainName);
        }
        let id = c.id.clone();
        if self.chains.contains_key(&id) {
            return Err(ArbitrumError::DuplicateChain(id.clone()));
        }
        self.chains.insert(id, c);
        Ok(())
    }

    pub fn chain_count(&self) -> usize {
        self.chains.len()
    }

    pub fn get_chain(&self, id: &str) -> Option<&Chain> {
        self.chains.get(id)
    }

    pub fn add_transaction(&mut self, t: Transaction) {
        self.transactions.insert(t.id.clone(), t);
    }

    pub fn get_transaction(&self, id: &str) -> Option<&Transaction> {
        self.transactions.get(id)
    }
    /// Iterate all chain entries in id-sorted order.
    pub fn chain_items(&self) -> impl Iterator<Item = &Chain> {
        self.chains.values()
    }
    /// Iterate all transaction entries in id-sorted order.
    pub fn transaction_items(&self) -> impl Iterator<Item = &Transaction> {
        self.transactions.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.chains.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.rpc_url)].join("\t")
            ));
        }
        for e in self.transactions.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.chain_id), flat(&e.from)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, ArbitrumError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(ArbitrumError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || ArbitrumError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_chain(Chain {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        rpc_url: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_transaction(Transaction {
                        id: v[0].to_string(),
                        chain_id: v[1].to_string(),
                        from: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = Arbitrum::new("Arbitrum");
        assert_eq!(a.name, "Arbitrum");
        assert_eq!(a.chain_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = Arbitrum::new("Arbitrum");
        let chain = Chain {
            id: "c1".into(),
            name: "Arbitrum One".into(),
            rpc_url: "https://arb1.arbitrum.io/rpc".into(),
        };
        a.add_chain(chain).unwrap();
        assert_eq!(a.chain_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = Arbitrum::new("Arbitrum");
        let chain = Chain {
            id: "x".into(),
            name: "".into(),
            rpc_url: "x".into(),
        };
        assert!(a.add_chain(chain).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = Arbitrum::new("Arbitrum");
        let chain = Chain {
            id: "x".into(),
            name: "X".into(),
            rpc_url: "x".into(),
        };
        a.add_chain(chain).unwrap();
        let chain2 = Chain {
            id: "x".into(),
            name: "X".into(),
            rpc_url: "x".into(),
        };
        assert!(a.add_chain(chain2).is_err());
    }
}
