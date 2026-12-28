# Referencia Rápida de TraySearch

Pulsa **`Windows + Z`** en cualquier momento (o haz clic en el icono de **TraySearch** en la bandeja del sistema) para abrir la barra de búsqueda flotante.

---

## Rutas de Archivos y Accesos Rápidos

Empieza a escribir cualquier unidad local, ruta o variable de entorno (ej. `C:\Windows\`, `%APPDATA%\`):

- **`Tab`** — Autocompleta el prefijo común o selecciona la única sugerencia disponible.
- **Doble `Tab`** — Expande un acceso rápido a su ruta real o URL completa.
- **`Enter`** — Abre el archivo o carpeta con la aplicación por defecto.
- **`Shift + Enter`** — Edita el archivo en el editor configurado, o abre una consola (`cmd`) si es una carpeta.
- **`Ctrl + Enter`** — Abre la carpeta contenedora en el Explorador (`/select`).
- **`Alt + Enter`** — Muestra la ventana nativa de **Propiedades** de Windows.
- **`Shift + Alt + Enter`** — Abre **Git Bash** en la carpeta (si está instalado).
- **`Ctrl + Shift + Enter`** — Reproduce el archivo o carpeta multimedia (si hay VLC / reproductor configurado).
- **Clic derecho / Tecla Menú** — Abre el menú contextual (copiar ruta, copiar como cadena de C, añadir/editar/eliminar alias).

### Comodines en nombres de archivo

- `*texto` *(prefijo)* — Busca archivos cuyo nombre contenga `texto` (ej. `C:\Windows\*32`).
- `texto$` *(sufijo)* — Coincidencia exacta o terminada en `texto` (ej. `C:\Windows\*exe$`).

---

## Páginas Web y Enlaces Rápidos

Escribe una dirección que empiece por `http://`, `https://`, `www.`, o terminada en `.com`, `.org`, `.net`, `.es`, `.edu`, `.gov`, `.int` o `.mil`:

- **`Enter`** — Abre la dirección en el navegador por defecto.
- **`Ctrl + Enter`** — Completa y abre como `.com`.
- **`Shift + Enter`** — Completa y abre como `.es`.

Puedes guardar cualquier URL como enlace rápido desde su menú contextual para abrirla después escribiendo solo unas letras.

---

## Calculadora

Escribe una expresión matemática para ver el resultado al instante; pulsa **`Enter`** para copiarlo al portapapeles. Admite notación científica (`1.234e2`), hexadecimal (`0xFF`) y binario (`0b1010`).

| Operador / Función | Ejemplo | Descripción |
| :--- | :--- | :--- |
| `+` `-` `*` `/` `%` | `2 + 3 * 4` | Aritmética básica y módulo |
| `**` / `pow(x, y)` | `2**8` / `pow(2, 8)` | Potencia |
| `<<` `>>` | `1 << 4` | Desplazamiento de bits izquierda / derecha |
| `!` | `5!` | Factorial (`0..=20`) |
| `sqrt(n)` / `cbrt(n)` | `sqrt(16)` | Raíz cuadrada / raíz cúbica |
| `log(n)` / `log10(n)` / `exp(n)` | `log10(1000)` | Logaritmo natural, base 10 y `e^n` |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan` | `sin(pi/4)` | Funciones trigonométricas |
| `sinh`, `cosh`, `tanh` | `cosh(0)` | Funciones hiperbólicas |
| `atan2(y, x)` / `hypot(x, y)` | `hypot(3, 4)` | Ángulo polar e hipotenusa |
| `max(a, b)` / `min(a, b)` | `max(2, 9)` | Máximo / mínimo de dos valores |
| `abs`, `floor`, `round`, `ceil` | `floor(2.7)` | Valor absoluto y redondeo |
| `toDegrees(a)` / `toRadians(a)` | `toDegrees(pi)` | Conversión entre radianes y grados |
| `hex(n)` / `bin(n)` | `hex(255)` / `bin(7)` | Convierte entero a `0x...` o `0b...` |
| `PI` / `pi`, `E` / `e` | `2 * pi` | Constantes matemáticas (admite prefijo `Math.`) |

---

## Transformaciones de Texto

Escribe dos o más palabras (al menos 4 caracteres) sin otra coincidencia para copiar el texto transformado:

- `Capital`, `minúsculas`, `MAYÚSCULAS`
- `minúsculasCamelCase`, `MayúsculasCamelCase`
- `minúsculas_con_guiones_bajos`, `MAYÚSCULAS_CON_GUIONES_BAJOS`
- `Cadena de C` (entrecomillada y escapada)

---

## Comandos, Historial y Trucos

- `*` — Lista todos los accesos rápidos de archivos y web definidos.
- `?` — Abre esta ventana de Referencia Rápida.
- `exit` — Guarda preferencias e historial y cierra TraySearch.
- **`Ctrl + C` / `Ctrl + X`** — Añade la sugerencia actual al historial.
- **`Supr` / `Retroceso`** — Elimina la sugerencia seleccionada del historial.

---

## Licencia

Copyright 2018-2026 **Ismael Aguilera**. Disponible bajo los términos de la licencia **Apache License, Version 2.0** (`https://www.apache.org/licenses/LICENSE-2.0`).
