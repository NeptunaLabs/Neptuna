use neptuna_api::searchparams::SearchParams;
use neptuna_db::role::Role;
use neptuna_shared::permission::Permission;
use strum::IntoEnumIterator;
use toasty::stmt::{List, Query};

use crate::roles::error::RolesError;

pub const OWNER_ROLE: &str = "owner";
pub const ADMIN_ROLE: &str = "admin";
pub const MEMBER_ROLE: &str = "member";

#[derive(Clone)]
pub struct Roles {
    db: toasty::Db,
}

impl Roles {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn sync_system_roles(&self) -> Result<(), RolesError> {
        let mut db = self.db.clone();

        for (name, description, permissions) in [
            (
                OWNER_ROLE,
                "Full access to every resource.",
                Permission::iter().collect(),
            ),
            (
                ADMIN_ROLE,
                "Full access to every resource, without managing roles and users.",
                Permission::iter()
                    .filter(|permission| {
                        *permission != Permission::UsersUpdate
                            && *permission != Permission::RolesCreate
                            && *permission != Permission::RolesUpdate
                    })
                    .collect(),
            ),
            (
                MEMBER_ROLE,
                "Read-only access to projects, environments and applications",
                vec![Permission::OrganizationsRead],
            ),
        ] {
            match Role::filter_by_name(name).first().exec(&mut db).await? {
                Some(mut role) => {
                    role.update()
                        .name(name)
                        .description(description)
                        .permissions(permissions)
                        .exec(&mut db)
                        .await?;
                }
                None => {
                    toasty::create!(Role {
                        name,
                        description,
                        permissions,
                        system: true,
                    })
                    .exec(&mut db)
                    .await?;
                }
            }
        }

        Ok(())
    }

    pub async fn create(
        &self,
        name: String,
        description: Option<String>,
        permissions: Vec<Permission>,
    ) -> Result<Role, RolesError> {
        let role = toasty::create!(Role {
            name,
            description,
            permissions,
        })
        .exec(&mut self.db.clone())
        .await?;

        Ok(role)
    }

    pub async fn update(
        &self,
        id: &str,
        name: Option<String>,
        description: Option<String>,
        permissions: Option<Vec<Permission>>,
    ) -> Result<Role, RolesError> {
        let mut db = self.db.clone();

        let mut role = Role::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(RolesError::NotFound(id.to_string()))?;

        let mut builder = role.update();

        if let Some(name) = name {
            builder = builder.name(name);
        };

        if let Some(description) = description {
            builder = builder.description(description);
        }

        if let Some(permissions) = permissions {
            builder = builder.permissions(permissions);
        }

        builder.exec(&mut db).await?;

        Ok(role)
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<Role>, RolesError> {
        Role::filter_by_id(id)
            .first()
            .exec(&mut self.db.clone())
            .await
            .map_err(RolesError::Database)
    }

    pub async fn get_by_name(&self, name: &str) -> Result<Option<Role>, RolesError> {
        Role::filter_by_name(name)
            .first()
            .exec(&mut self.db.clone())
            .await
            .map_err(RolesError::Database)
    }

    pub async fn paginate(&self, params: &SearchParams) -> Result<Vec<Role>, RolesError> {
        let query = Query::<List<Role>>::all();

        let query = params.search(query, Role::fields().name());

        let query = params.paginate(
            query,
            Role::fields().name(),
            Role::fields().created_at(),
            Role::fields().id(),
        );

        let roles = query.exec(&mut self.db.clone()).await?;

        Ok(roles)
    }

    pub async fn count(&self) -> Result<u64, RolesError> {
        Role::all()
            .count()
            .exec(&mut self.db.clone())
            .await
            .map_err(RolesError::Database)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RolesError> {
        let mut db = self.db.clone();

        Role::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or(RolesError::NotFound(id.to_string()))?
            .delete()
            .exec(&mut db)
            .await?;

        Ok(())
    }
}
