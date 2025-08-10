use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use outro_08::{Status, Ticket, TicketDraft, TicketId, TicketStore};
use serde::Deserialize;
use ticket_fields::{TicketDescription, TicketTitle};
use tokio::sync::Mutex;

#[derive(Default, Clone)]
struct AppState {
    pub ticket_store: Arc<Mutex<TicketStore>>,
}

#[tokio::main]
async fn main() {
    let shared_state = AppState::default();
    let app = Router::new()
        .route("/", get(|| async { "Hello world!" }))
        .route("/ticket", post(create_ticket))
        .route("/ticket/{id}", get(get_ticket))
        .route("/ticket/{id}", patch(patch_ticket))
        .route("/tickets", get(get_tickets))
        .with_state(shared_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn create_ticket(
    State(state): State<AppState>,
    Json(payload): Json<TicketDraft>,
) -> (StatusCode, Json<TicketId>) {
    let mut store = state.ticket_store.lock().await;
    let id = store.add_ticket(payload);
    return (StatusCode::CREATED, Json(id));
}

async fn get_ticket(
    State(state): State<AppState>,
    Path(id): Path<TicketId>,
) -> Result<Json<Ticket>, StatusCode> {
    let store = state.ticket_store.lock().await;
    let Some(ticket) = store.get(id) else {
        return Err(StatusCode::NOT_FOUND);
    };
    Ok(Json(ticket.clone()))
}

async fn patch_ticket(
    State(state): State<AppState>,
    Path(id): Path<TicketId>,
    Json(payload): Json<PatchTicket>,
) -> Result<StatusCode, StatusCode> {
    let mut store = state.ticket_store.lock().await;
    let Some(ticket) = store.get_mut(id) else {
        return Err(StatusCode::NOT_FOUND);
    };

    if let Some(title) = payload.title {
        ticket.set_title(title);
    }

    if let Some(description) = payload.description {
        ticket.set_description(description);
    }

    if let Some(status) = payload.status {
        ticket.set_status(status);
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn get_tickets(State(state): State<AppState>) -> Json<Vec<Ticket>> {
    let store = state.ticket_store.lock().await;
    Json(store.get_tickets())
}

#[derive(Deserialize)]
struct PatchTicket {
    title: Option<TicketTitle>,
    description: Option<TicketDescription>,
    status: Option<Status>,
}
