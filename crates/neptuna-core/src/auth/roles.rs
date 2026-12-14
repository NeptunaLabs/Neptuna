use neptuna_db::role::Role;
use neptuna_shared::permission::Permission;
use strum::IntoEnumIterator;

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

    pub async fn sync_system_roles(&self) -> Result<(), toasty::Error> {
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
                Permission::iter().collect(),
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
}
