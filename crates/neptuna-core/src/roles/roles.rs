use neptuna_api::searchparams::SearchParams;
use neptuna_db::role::Role;
use neptuna_shared::permission::Permission;
use toasty::stmt::{List, Query};

use crate::roles::error::RolesError;

#[derive(Clone)]
pub struct Roles {
    db: toasty::Db,
}

impl Roles {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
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
