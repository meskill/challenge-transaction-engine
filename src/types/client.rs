use crate::types::Amount;

/// Represents a client's ID.
///
/// Clients are represented by u16 integers
///
/// ```rust
/// use challenge_transaction_engine::types::ClientId;
///
/// let client_id = ClientId::from(5);
/// ```
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, Display, From, Serialize, Deserialize)]
#[cfg_attr(test, derive(PartialOrd, Ord))]
#[display("ClientId({_0})")]
#[serde(transparent)]
pub struct ClientId(u16);

/// Represents a client's account.
/// ```rust
/// use challenge_transaction_engine::types::{Client, ClientId};
///
/// let client = Client::new(ClientId::from(5));
/// ``````
#[derive(Debug, Clone, PartialEq, Eq, Display, Serialize, Deserialize)]
#[display("Client(id: {id}, available: {available}, held: {held}, locked: {locked})")]
#[serde(into = "ClientSerialized")]
pub struct Client {
    #[serde(rename = "client")]
    pub id: ClientId,
    pub available: Amount,
    pub held: Amount,
    pub locked: bool,
}

/// Custom serialization intermediate type for `Client` to serialize calculated `total` field.
#[derive(Serialize)]
pub struct ClientSerialized {
    #[serde(rename = "client")]
    id: ClientId,
    available: Amount,
    held: Amount,
    total: Amount,
    locked: bool,
}

impl Client {
    /// Creates a new client with the given ID and zeroed amounts.
    pub fn new(id: ClientId) -> Self {
        Self {
            id,
            available: Default::default(),
            held: Default::default(),
            locked: Default::default(),
        }
    }
}

impl From<Client> for ClientSerialized {
    fn from(client: Client) -> Self {
        let total = client.available + client.held;

        Self {
            id: client.id,
            available: client.available,
            held: client.held,
            total,
            locked: client.locked,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn test_client_id_deserialization() {
        let client_id = ClientId::from(5);

        let s = serde_json::to_string(&client_id).unwrap();
        assert_eq!(s, "5");

        let client_id: ClientId = serde_json::from_str(&s).unwrap();
        assert_eq!(client_id, ClientId::from(5));
    }

    #[test]
    fn test_client_serialization_json() {
        let clients = vec![
            Client {
                id: ClientId::from(5),
                available: Amount::from(dec!(100.23)),
                held: Amount::from(dec!(15.18)),
                locked: false,
            },
            Client {
                id: ClientId::from(7),
                available: Amount::from(dec!(77.33)),
                held: Amount::from(dec!(25.18)),
                locked: true,
            },
        ];

        let s = serde_json::to_string_pretty(&clients).unwrap();
        assert_eq!(
            s,
            r#"[
  {
    "client": 5,
    "available": 100.23,
    "held": 15.18,
    "total": 115.41,
    "locked": false
  },
  {
    "client": 7,
    "available": 77.33,
    "held": 25.18,
    "total": 102.51,
    "locked": true
  }
]"#
        );
    }

    #[test]
    fn test_client_serialization_csv() {
        let clients = vec![
            Client {
                id: ClientId::from(5),
                available: Amount::from(dec!(100.23)),
                held: Amount::from(dec!(15.18)),
                locked: false,
            },
            Client {
                id: ClientId::from(7),
                available: Amount::from(dec!(77.33)),
                held: Amount::from(dec!(25.18)),
                locked: true,
            },
        ];

        let mut buf = Vec::new();
        let mut writer = csv::Writer::from_writer(&mut buf);

        for client in &clients {
            writer.serialize(client).unwrap();
        }

        drop(writer);

        assert_eq!(
            str::from_utf8(&buf).unwrap(),
            r#"client,available,held,total,locked
5,100.23,15.18,115.41,false
7,77.33,25.18,102.51,true
"#
        );
    }
}
