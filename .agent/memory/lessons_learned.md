# Lessons Learned — ligero-core

> MEMORIA ACTIVA. Se lee completa al inicio de sesión.
> Reglas de fases viejas: ver `lessons_learned_archive.md` (NO se lee
> automático, solo por grep/keyword si la tarea actual toca esa fase).
> Regla de rotación: este archivo debe contener solo las reglas de las
> últimas 2 fases. Al cerrar una fase nueva, la más vieja de las que
> quedan acá pasa al archivo y se reemplaza por una línea de índice abajo.

## Índice de reglas archivadas

(vacío todavía)

---

## Reglas activas

(Las Reglas de Oro nuevas se agregan acá con este formato:)

### Regla de Oro 1.1 [CI]: Configuración válida de cargo-deny

**Error:** `cargo-deny` rechazó `deny.toml` por `unmaintained = "warn"` (valor inválido) y por la clave obsoleta `vulnerability = "deny"`.

**Root Cause:** las versiones recientes de cargo-deny cambian el esquema (valores permitidos y claves eliminadas).

**Solución:** usar `unmaintained = "workspace"` (o all/transitive/none) y omitir `vulnerability` (siempre deny). Ejecutar en runner Linux (`ubuntu-latest`) porque la acción es container-only.

**Regla de Oro:** *validar el esquema de deny.toml contra la versión de cargo-deny en uso; ejecutar cargo-deny solo en Linux.*

### Regla de Oro 1.2 [Build]: Tipos generados por Slint

**Error:** conflicto de nombre `Champion` entre el struct definido a mano y el generado por `slint::include_modules!`.

**Root Cause:** Slint genera structs para los tipos declarados en el `.slint`; redefinirlos en Rust duplica el símbolo.

**Solución:** eliminar la definición manual y usar el tipo generado; habilitar la feature `json` de `reqwest` para `.json()`.

**Regla de Oro:** *no redefinir en Rust los tipos declarados en el .slint; usar los generados por include_modules.*
