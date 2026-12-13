use neptuna_db::organization::Organization;

use crate::organizations::error::OrganizationsError;

#[derive(Clone)]
pub struct Organizations {
    db: toasty::Db,
}

impl Organizations {
    pub fn new(db: toasty::Db) -> Self {
        Self { db }
    }

    pub async fn sync_default_organization(&self) -> Result<(), OrganizationsError> {
        let mut db = self.db.clone();

        let organization_count = Organization::all().count().exec(&mut db).await?;

        if organization_count > 0 {
            return Ok(());
        }

        toasty::create!(Organization {
            name: "Organization",
            system: true,
        })
        .exec(&mut db)
        .await?;

        Ok(())
    }

    pub async fn create(&self, name: &str) -> Result<Organization, OrganizationsError> {
        let organization = toasty::create!(Organization { name })
            .exec(&mut self.db.clone())
            .await?;

        Ok(organization)
    }

    pub async fn update(
        &self,
        id: &str,
        name: Option<String>,
    ) -> Result<Organization, OrganizationsError> {
        let mut db = self.db.clone();

        let mut organization = Organization::filter_by_id(id)
            .first()
            .exec(&mut db)
            .await?
            .ok_or_else(|| OrganizationsError::OrganizationNotFound(id.to_string()))?;

        let mut builder = organization.update();

        if let Some(name) = name {
            builder = builder.name(name);
        }

        builder.exec(&mut db).await?;

        Ok(organization)
    }

    pub async fn get_all(&self) -> Result<Vec<Organization>, OrganizationsError> {
        let organizations = Organization::all().exec(&mut self.db.clone()).await?;

        Ok(organizations)
    }

    pub async fn get_by_id(&self, id: &str) -> Result<Option<Organization>, OrganizationsError> {
        let organization = Organization::filter_by_id(id)
            .first()
            .exec(&mut self.db.clone())
            .await?;

        Ok(organization)
    }

    pub async fn get_system(&self) -> Result<Organization, OrganizationsError> {
        let organization = Organization::filter(Organization::fields().system().eq(true))
            .first()
            .exec(&mut self.db.clone())
            .await?
            .ok_or(OrganizationsError::SystemOrganizationNotFound)?;

        Ok(organization)
    }

    pub async fn delete(&self, id: &str) -> Result<(), OrganizationsError> {
        Organization::delete_by_id(&mut self.db.clone(), id).await?;

        Ok(())
    }
}
