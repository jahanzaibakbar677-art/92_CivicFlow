//! Extractors: the authenticated actor, and JSON/query/path with uniform errors.
use crate::{
    auth::verify_token,
    error::{ApiError, ApiResult},
    state::AppState,
};
use axum::{
    extract::{FromRequest, FromRequestParts, Path, Query, Request},
    http::{header::AUTHORIZATION, request::Parts, Method},
    Json,
};
use civicflow_core::{Permission, Role};
use serde::de::DeserializeOwned;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone)]
pub struct Actor {
    pub id: Uuid,
    pub role: Role,
    pub department_id: Option<Uuid>,
    /// The user's municipality, or the one a platform admin selected by header.
    pub municipality_id: Option<Uuid>,
}

/// Record-level visibility derived from the actor; applied by repositories.
#[derive(Debug, Clone, Copy)]
pub struct Scope {
    pub municipality: Uuid,
    pub department: Option<Uuid>,
    pub citizen: Option<Uuid>,
    pub worker: Option<Uuid>,
    pub inspector: Option<Uuid>,
}

impl Actor {
    pub fn require(&self, permission: Permission) -> ApiResult<()> {
        if self.role.can(permission) {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        }
    }

    pub fn tenant(&self) -> ApiResult<Uuid> {
        self.municipality_id.ok_or_else(|| {
            ApiError::BadRequest("X-Municipality-Id header is required for platform administrators".into())
        })
    }

    /// The single department the actor is confined to, if any.
    pub fn department_scope(&self) -> Option<Uuid> {
        match self.role {
            Role::DepartmentManager | Role::Dispatcher | Role::FieldWorker => self.department_id,
            _ => None,
        }
    }

    pub fn require_department(&self, department: Uuid) -> ApiResult<()> {
        match self.department_scope() {
            Some(own) if own != department => Err(ApiError::Forbidden),
            _ => Ok(()),
        }
    }

    pub fn scope(&self) -> ApiResult<Scope> {
        let own = |role: Role| (self.role == role).then_some(self.id);
        Ok(Scope {
            municipality: self.tenant()?,
            department: match self.role {
                Role::FieldWorker => None, // narrowed by assignment instead
                _ => self.department_scope(),
            },
            citizen: own(Role::Citizen),
            worker: own(Role::FieldWorker),
            inspector: own(Role::Inspector),
        })
    }
}

#[derive(sqlx::FromRow)]
struct SessionRow {
    role: Role,
    department_id: Option<Uuid>,
    municipality_id: Option<Uuid>,
    token_version: i32,
    active: bool,
}

impl FromRequestParts<AppState> for Actor {
    type Rejection = ApiError;

    /// The account is re-read on every request so suspension, role changes and
    /// password changes take effect immediately rather than at token expiry.
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized("missing bearer token"))?;
        let claims = verify_token(&state.config.jwt_secret, token)?;
        let user: SessionRow = sqlx::query_as(
            "SELECT u.role, u.department_id, u.municipality_id, u.token_version,
                    (u.status = 'active' AND COALESCE(m.active, TRUE)) AS active
             FROM users u LEFT JOIN municipalities m ON m.id = u.municipality_id
             WHERE u.id = $1",
        )
        .bind(claims.sub)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::Unauthorized("account no longer exists"))?;
        if !user.active || user.token_version != claims.tv {
            return Err(ApiError::Unauthorized("session is no longer valid"));
        }
        if user.role == Role::Auditor && !matches!(parts.method, Method::GET | Method::HEAD) {
            return Err(ApiError::Forbidden);
        }
        let mut municipality_id = user.municipality_id;
        if user.role == Role::PlatformAdmin {
            if let Some(raw) = parts.headers.get("x-municipality-id") {
                let id = raw
                    .to_str()
                    .ok()
                    .and_then(|v| Uuid::parse_str(v).ok())
                    .ok_or_else(|| ApiError::BadRequest("X-Municipality-Id must be a UUID".into()))?;
                let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM municipalities WHERE id = $1)")
                    .bind(id)
                    .fetch_one(&state.db)
                    .await?;
                if !exists {
                    return Err(ApiError::NotFound("municipality"));
                }
                municipality_id = Some(id);
            }
        }
        Ok(Actor { id: claims.sub, role: user.role, department_id: user.department_id, municipality_id })
    }
}

pub struct ValidJson<T>(pub T);

impl<T: DeserializeOwned + Validate> FromRequest<AppState> for ValidJson<T> {
    type Rejection = ApiError;
    async fn from_request(req: Request, state: &AppState) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state).await.map_err(|e| ApiError::BadRequest(e.body_text()))?;
        validate(&value)?;
        Ok(Self(value))
    }
}

fn validate(value: &impl Validate) -> ApiResult<()> {
    value.validate().map_err(|e| {
        let mut details = serde_json::to_value(e).unwrap_or_default();
        redact_values(&mut details);
        ApiError::Validation(details)
    })
}

/// The validator echoes rejected input, which may be a password.
fn redact_values(node: &mut serde_json::Value) {
    match node {
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::Object(params)) = map.get_mut("params") {
                params.remove("value");
            }
            map.values_mut().for_each(redact_values);
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(redact_values),
        _ => {}
    }
}

pub struct ValidQuery<T>(pub T);

impl<T: DeserializeOwned + Validate + Send> FromRequestParts<AppState> for ValidQuery<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let Query(value) =
            Query::<T>::from_request_parts(parts, state).await.map_err(|e| ApiError::BadRequest(e.body_text()))?;
        validate(&value)?;
        Ok(Self(value))
    }
}

pub struct ApiPath<T>(pub T);

impl<T: DeserializeOwned + Send> FromRequestParts<AppState> for ApiPath<T> {
    type Rejection = ApiError;
    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        Path::<T>::from_request_parts(parts, state)
            .await
            .map(|Path(v)| Self(v))
            .map_err(|e| ApiError::BadRequest(e.body_text()))
    }
}
