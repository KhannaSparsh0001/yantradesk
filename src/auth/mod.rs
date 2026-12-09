use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{FromRequestParts, State},
    http::{header::AUTHORIZATION, request::Parts},
    Json,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{db::repo, error::AppError, AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub exp: usize,
}

#[derive(Debug, Clone)]
pub struct AuthSupervisor {
    pub id: String,
    pub email: String,
    pub role: String,
}

impl FromRequestParts<AppState> for AuthSupervisor {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".into()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Invalid Authorization scheme".into()))?;

        let decoded = decode::<Claims>(
            token,
            &DecodingKey::from_secret(state.config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized("Invalid or expired token".into()))?;

        Ok(AuthSupervisor {
            id: decoded.claims.sub,
            email: decoded.claims.email,
            role: decoded.claims.role,
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub supervisor: SupervisorInfo,
}

#[derive(Debug, Serialize)]
pub struct SupervisorInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    pub role: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let supervisor = repo::find_supervisor_by_email(&state.db, &payload.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

    let parsed_hash = PasswordHash::new(&supervisor.password_hash)
        .map_err(|_| AppError::Internal("Stored password hash invalid".into()))?;

    Argon2::default()
        .verify_password(payload.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid email or password".into()))?;

    let exp = (Utc::now() + Duration::hours(state.config.jwt_expiry_hours)).timestamp() as usize;
    let claims = Claims {
        sub: supervisor.id.clone(),
        email: supervisor.email.clone(),
        role: supervisor.role.clone(),
        exp,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT encode failed: {e}")))?;

    let _ = repo::append_audit_log(
        &state.db,
        repo::AuditEntry {
            ticket_id: None,
            actor_id: Some(&supervisor.id),
            stage: "AUTH_LOGIN",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("SUPERVISOR_JWT_ISSUED"),
            decision_summary: "Supervisor authenticated",
            guard_passed: None,
            raw_json_payload: &json!({ "email": supervisor.email }).to_string(),
        },
    )
    .await;

    Ok(Json(LoginResponse {
        token,
        supervisor: SupervisorInfo {
            id: supervisor.id,
            email: supervisor.email,
            name: supervisor.name,
            role: supervisor.role,
        },
    }))
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

pub async fn change_password(
    sup: AuthSupervisor,
    State(state): State<AppState>,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if payload.new_password.trim().len() < 6 {
        return Err(AppError::BadRequest(
            "New password must be at least 6 characters".into(),
        ));
    }

    let supervisor = repo::find_supervisor_by_id(&state.db, &sup.id)
        .await?
        .ok_or_else(|| AppError::NotFound("Supervisor account not found".into()))?;

    let parsed_hash = PasswordHash::new(&supervisor.password_hash)
        .map_err(|_| AppError::Internal("Stored password hash invalid".into()))?;

    Argon2::default()
        .verify_password(payload.current_password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Current password is incorrect".into()))?;

    let salt = SaltString::encode_b64(uuid::Uuid::new_v4().as_bytes())
        .map_err(|e| AppError::Internal(format!("Salt error: {e}")))?;
    let new_hash = Argon2::default()
        .hash_password(payload.new_password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(format!("Password hash failed: {e}")))?
        .to_string();

    repo::update_supervisor_password(&state.db, &sup.id, &new_hash).await?;

    let _ = repo::append_audit_log(
        &state.db,
        repo::AuditEntry {
            ticket_id: None,
            actor_id: Some(&sup.id),
            stage: "AUTH_SECURITY",
            sie_model_used: None,
            confidence_score: None,
            rule_evaluated: Some("SUPERVISOR_PASSWORD_UPDATED"),
            decision_summary: "Supervisor updated account password",
            guard_passed: None,
            raw_json_payload: &json!({ "supervisor_id": sup.id }).to_string(),
        },
    )
    .await;

    Ok(Json(json!({ "ok": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, seed::seed_if_empty};

    #[tokio::test]
    async fn test_seeded_supervisor_password_and_jwt() {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        seed_if_empty(&pool).await.unwrap();

        let sup = repo::find_supervisor_by_email(&pool, "admin@yantradesk.in")
            .await
            .unwrap()
            .expect("Seeded supervisor missing");

        let parsed = PasswordHash::new(&sup.password_hash).unwrap();
        assert!(Argon2::default()
            .verify_password(b"admin123", &parsed)
            .is_ok());

        let exp = (Utc::now() + Duration::hours(1)).timestamp() as usize;
        let claims = Claims {
            sub: sup.id.clone(),
            email: sup.email.clone(),
            role: sup.role.clone(),
            exp,
        };
        let secret = "test-secret";
        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap();

        let decoded = decode::<Claims>(
            &token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .unwrap();
        assert_eq!(decoded.claims.sub, "sup-001");
    }
}
