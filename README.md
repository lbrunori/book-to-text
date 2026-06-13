# B2Text

**EPUB to Text Chapter Extractor** - Una aplicación TUI para extraer capítulos de archivos EPUB y exportarlos como archivos de texto.

## Características

- 🔍 **Búsqueda inteligente**: Fuzzy finder integrado que busca archivos `.epub` en tu home directory mientras escribís
- 📖 **Extracción de capítulos**: Lee el EPUB y muestra todos los capítulos disponibles
- ✅ **Selección múltiple**: Elegí qué capítulos exportar con checkboxes
- 📝 **Múltiples formatos**: Exportá en texto plano, Markdown o HTML
- 🎨 **TUI estilizada**: Interfaz con estilo inspirado en OpenCode, colores monocromáticos y ASCII art
- 📁 **Nombres automáticos**: Los archivos se nombran automáticamente como `nombre_libro_ch_01.txt`

## Instalación

### Requisitos

- [Rust](https://rustup.rs/) (edición 2021 o superior)

### Build

```bash
# Clonar el repositorio
git clone https://github.com/tu-usuario/book-to-text.git
cd book-to-text

# Build en modo desarrollo
cargo build

# Build en modo release
cargo build --release

# Instalar globalmente
cargo install --path .
```

## Uso

```bash
# Ejecutar la aplicación
cargo run

# O si está instalado
b2text
```

### Flujo de uso

1. **Búsqueda de EPUB**: Escribí el nombre de un archivo `.epub` y el fuzzy finder buscará automáticamente en tu home directory
2. **Navegar resultados**: Usá `↑/↓` para navegar entre los archivos encontrados
3. **Cargar**: Presioná `Enter` para cargar el EPUB seleccionado
4. **Elegir formato**: Seleccioná el formato de salida (Texto plano, Markdown o HTML)
5. **Seleccionar capítulos**: Usá `Space` para marcar/desmarcar capítulos, `a` para seleccionar todos, `n` para deseleccionar todos
6. **Exportar**: Presioná `Enter` para exportar los capítulos seleccionados

Los archivos se generan junto al EPUB original en el mismo directorio.

## Atajos de teclado

### Pantalla de búsqueda

| Tecla | Acción |
|-------|--------|
| `Type` | Buscar archivos `.epub` |
| `↑/↓` | Navegar resultados |
| `Enter` | Seleccionar y cargar EPUB |
| `Tab` | Cambiar foco al botón Load |
| `Esc` | Resetear |
| `q` | Salir |

### Pantalla de selección

| Tecla | Acción |
|-------|--------|
| `↑/↓` | Navegar (formato o capítulos) |
| `Space` | Toggle selección de capítulo |
| `a` | Seleccionar todos |
| `n` | Deseleccionar todos |
| `Tab` | Cambiar sección |
| `Enter` | Exportar capítulos |
| `Esc` | Volver atrás |
| `q` | Salir |

### Pantalla de éxito

| Tecla | Acción |
|-------|--------|
| `Enter` | Exportar otro archivo |
| `q` | Salir |

## Estructura del proyecto

```
book-to-text/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs           # Módulos públicos
│   ├── main.rs          # Entry point
│   ├── epub.rs          # Lectura y parsing de EPUB
│   ├── converter.rs     # Conversión HTML → texto/markdown/html
│   ├── export.rs        # Exportación a archivos .txt
│   ├── fuzzy.rs         # Fuzzy finder para búsqueda de archivos
│   └── tui/
│       ├── theme.rs     # Paleta de colores estilo OpenCode
│       ├── app.rs       # Estado de la aplicación
│       ├── ui.rs        # Renderizado de la interfaz
│       └── mod.rs       # Event loop principal
── tests/
    └── integration_test.rs  # Tests de integración
```

## Tests

```bash
# Ejecutar todos los tests
cargo test

# Tests unitarios
cargo test --lib

# Tests de integración
cargo test --test integration_test

# Con output detallado
cargo test -- --nocapture
```

**61 tests passing** con cobertura en:
- Parsing de EPUB
- Conversión de formatos
- Sanitización de nombres de archivo
- Estado de la aplicación
- Fuzzy finder

## Dependencias

| Crate | Versión | Propósito |
|-------|---------|-----------|
| `ratatui` | 0.29 | Framework TUI |
| `crossterm` | 0.28 | Backend de terminal |
| `epub` | 2.1 | Parsing de archivos EPUB |
| `html2text` | 0.13 | HTML → texto plano |
| `html2md` | 0.2 | HTML → Markdown |
| `dirs` | 5.0 | Obtener home directory |
| `anyhow` | 1.0 | Manejo de errores |
| `tempfile` | 3.10 | Tests con archivos temporales |

## Ejemplo de salida

```
libro_ch_01.txt
libro_ch_02.txt
libro_ch_03.txt
...
```

## Licencia

MIT
