# 📝 TODO App — Rust Backend

Aplicación **TODO List** desarrollada en **Rust** usando **Actix-web**, **SeaORM**, **Tera** y **PostgreSQL**.  
Proyecto enfocado en aprendizaje de backend moderno con Rust y un CRUD web completo.

---

## 🚀 Qué hace la aplicación

- Crear tareas
- Listar tareas
- Editar tareas
- Marcar / desmarcar tareas
- Eliminar tareas
- Página 404 personalizada
- Configuración mediante variables de entorno
- Persistencia en PostgreSQL

---

## 🌐 Rutas del Servidor

| Método | Ruta | Descripción |
|------|------|------------|
| GET | `/` | Mostrar lista de tareas |
| POST | `/add` | Crear nueva tarea |
| GET | `/toggle/{id}` | Cambiar estado de la tarea |
| GET | `/edit/{id}` | Formulario de edición |
| POST | `/update/{id}` | Guardar cambios |
| GET | `/delete/{id}` | Eliminar tarea |

---

## ▶️ Ejecución

```bash
cargo run
