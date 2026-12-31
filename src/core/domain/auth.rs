use crate::utils::domains_ids::{OrganizationID, TenantID};
use serde::{Deserialize, Serialize};

pub use perms::{Claims, Role, Token};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthLogin {
    pub username: String,
    pub password: String,
    pub tenant_id: Option<TenantID>,
    pub organization_id: Option<OrganizationID>,
}
