use sea_orm::{
    DatabaseConnection, EntityTrait, ActiveModelTrait, Set,
    ColumnTrait, QueryFilter
};
use jsonwebtoken::{encode, Header, EncodingKey};
use serde::{Serialize, Deserialize};
use actix_web::{web, HttpResponse};
use chrono::{Utc, Duration};
use bcrypt::verify;
use tera::Tera;

use crate::models::{LoginForm, NewTask};
use crate::entities::{user, todo};

// =========================
// Página principal (PROTEGIDA)
// =========================
pub async fn index(
    tmpl: web::Data<Tera>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let tasks = todo::Entity::find()
        .all(db.get_ref())
        .await
        .unwrap();

    let mut ctx = tera::Context::new();
    ctx.insert("tasks", &tasks);

    let rendered = tmpl.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().body(rendered)
}

// =========================
// Agregar tarea
// =========================
pub async fn add_task(
    form: web::Form<NewTask>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let new = todo::ActiveModel {
        title: Set(form.title.clone()),
        done: Set(false),
        ..Default::default()
    };

    new.insert(db.get_ref()).await.unwrap();

    HttpResponse::SeeOther()
        .append_header(("Location", "/"))
        .finish()
}

// =========================
// Toggle (tachar / destachar)
// =========================
pub async fn toggle_task(
    path: web::Path<i32>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let id = path.into_inner();

    if let Some(task) = todo::Entity::find_by_id(id)
        .one(db.get_ref())
        .await
        .unwrap()
    {
        let mut task: todo::ActiveModel = task.into();
        task.done = Set(!task.done.unwrap());
        task.update(db.get_ref()).await.unwrap();
    }

    HttpResponse::SeeOther()
        .append_header(("Location", "/"))
        .finish()
}

// =========================
// Formulario de edición
// =========================
pub async fn edit_form(
    path: web::Path<i32>,
    tmpl: web::Data<Tera>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let id = path.into_inner();

    let task = todo::Entity::find_by_id(id)
        .one(db.get_ref())
        .await
        .unwrap();

    let mut ctx = tera::Context::new();
    ctx.insert("task", &task);

    let rendered = tmpl.render("edit.html", &ctx).unwrap();
    HttpResponse::Ok().body(rendered)
}

// =========================
// Actualizar tarea
// =========================
pub async fn update_task(
    path: web::Path<i32>,
    form: web::Form<NewTask>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let id = path.into_inner();

    if let Some(task) = todo::Entity::find_by_id(id)
        .one(db.get_ref())
        .await
        .unwrap()
    {
        let mut task: todo::ActiveModel = task.into();
        task.title = Set(form.title.clone());
        task.update(db.get_ref()).await.unwrap();
    }

    HttpResponse::SeeOther()
        .append_header(("Location", "/"))
        .finish()
}

// =========================
// Eliminar tarea
// =========================
pub async fn delete_task(
    path: web::Path<i32>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let id = path.into_inner();

    let _ = todo::Entity::delete_by_id(id)
        .exec(db.get_ref())
        .await;

    HttpResponse::SeeOther()
        .append_header(("Location", "/"))
        .finish()
}

// =========================
// 404
// =========================
pub async fn not_found(
    tmpl: web::Data<Tera>,
) -> HttpResponse {
    let mut ctx = tera::Context::new();
    ctx.insert("message", "La página que buscas no existe");

    let rendered = tmpl.render("404.html", &ctx).unwrap();

    HttpResponse::NotFound().body(rendered)
}

// =========================
// JWT Claims
// =========================
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

// =========================
// Login
// =========================
pub async fn login(
    form: web::Form<LoginForm>,
    db: web::Data<DatabaseConnection>,
) -> HttpResponse {
    let user = user::Entity::find()
        .filter(user::Column::Username.eq(form.username.clone()))
        .one(db.get_ref())
        .await
        .unwrap();

    if user.is_none() {
        return HttpResponse::Unauthorized().body("Usuario no encontrado");
    }

    let user = user.unwrap();

    if !verify(&form.password, &user.password_hash).unwrap() {
        return HttpResponse::Unauthorized().body("Contraseña incorrecta");
    }

    let expiration = (Utc::now() + Duration::hours(1)).timestamp() as usize;

    let claims = Claims {
        sub: user.username.clone(),
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret("SUPER_SECRETO".as_ref()),
    )
    .unwrap();

    HttpResponse::Ok().body(token)
}
