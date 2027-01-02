# Spotifast (fork no oficial para Windows)

[English](README.md) · **Español**

[Descargar](https://github.com/fevegit/spotifast/releases/latest) · [Proyecto original](https://github.com/crmne/spotifast) · [Contribuir](#contribuir)

Un cliente nativo de Spotify para Windows, escrito en Rust, basado en
[Spotifast](https://github.com/crmne/spotifast) de Carmine Paolino y rediseñado
para parecerse más a la aplicación de escritorio de Spotify.

> Es un proyecto no oficial. No está afiliado a Spotify ni cuenta con su respaldo
> o patrocinio. Spotify es una marca de Spotify AB.

![Canciones favoritas](customization/screenshots/liked-es.jpg)

## Por qué este fork

Creé este fork porque me gustaba el rendimiento y la filosofía de Spotifast, pero
su interfaz no terminaba de convencerme. Quería disfrutar de una alternativa
nativa y ligera con una experiencia visual lo más parecida posible a Spotify
oficial. Por eso decidí personalizarla y compartir el resultado con la comunidad.

No tengo intención de mantener activamente este fork. Cualquier persona que
quiera mejorarlo, corregir errores o añadir funcionalidades es bienvenida a
contribuir. Revisaré las contribuciones ocasionalmente, sin comprometerme a
ofrecer soporte ni actualizaciones periódicas.

## Qué cambia

- Barra superior, biblioteca, páginas de listas y de Canciones favoritas, barra de
  reproducción y menús contextuales distribuidos como en Spotify de escritorio.
- Un panel «Sonando ahora» con la portada, el artista, los créditos y la
  siguiente canción.
- Figtree como tipografía de la interfaz.
- Correcciones de los saltos del control de volumen y de las fotos de artista que
  no cargaban.

Todo lo demás, incluida la reproducción, Spotify Connect, el minirreproductor
Winamp y MilkDrop, viene de Spotifast. Está explicado en su
[documentación](https://spotifast.rocks/).

| Inicio | Artista |
|---|---|
| ![Inicio](customization/screenshots/home-es.jpg) | ![Página de artista](customization/screenshots/artist-es.jpg) |

Las capturas son de la propia aplicación con su biblioteca de ejemplo, no de una
cuenta real.

## Instalación

Necesitas Windows 10 u 11 (x64) y Spotify Premium.

1. En la [última release](https://github.com/fevegit/spotifast/releases/latest),
   descarga el instalador `.msi`, o el `.zip` para usarlo en modo portátil. Los
   binarios no están firmados con certificado, así que SmartScreen puede avisarte.
   `checksums.txt` recoge sus SHA-256.
2. Crea una aplicación en el
   [panel de desarrolladores de Spotify](https://developer.spotify.com/dashboard)
   con la URI de redirección `http://127.0.0.1:8989/login` y **Web API** marcada,
   pega su Client ID en Spotifast e inicia sesión.
   [Guía paso a paso](https://spotifast.rocks/getting-started/#make-a-spotify-app)
   (en inglés).
3. Para reproducir en este equipo, sigue la configuración de
   [Spotify Soloist](https://spotifast.rocks/soloist/) que ofrece la aplicación, o
   elige el reproductor integrado.

El instalador **sustituye al Spotifast original si lo tienes instalado** y
conserva sus ajustes y tu sesión. La aplicación solo se actualiza desde las
releases de este repositorio.

## Rendimiento

Frente a Spotifast 0.19.0 original, ambos compilados desde el código con la
biblioteca de ejemplo, en un i7-12700KF, RTX 3070, 32 GB y Windows 11. Medianas
de 5 ejecuciones (7 en navegación y scroll).

| Original → este fork | Aparición de la ventana (ms) | RAM residente (MiB) | RAM privada (MiB) | CPU (% de un núcleo) | GPU (%) |
|---|---|---|---|---|---|
| Reposo | 266 → 269 | 133 → 133 | 124 → 125 | 0,0 → 0,0 | 0,0 → 0,0 |
| Minimizado | 261 → 264 | 131 → 133 | 125 → 127 | 0,4 → 0,4 | 0,0 → 0,0 |
| Navegación | 254 → 249 | 136 → 137 | 133 → 135 | 3,6 → 2,8 | 0,0 → 0,0 |
| Scroll | 250 → 254 | 135 → 135 | 126 → 128 | 15,5 → 13,1 | 1,4 → 1,2 |
| Reproducción (demo) | 264 → 259 | 132 → 133 | 122 → 127 | 0,0 → 0,0 | 0,0 → 0,0 |

En resumen: el rendimiento es prácticamente el del original. Las pruebas simulan
la actividad y no reproducen audio. Para repetirlas, consulta
[customization/](customization/README.md).

## Limitaciones conocidas

- Solo Windows x64. Las demás plataformas del original no se compilan ni se prueban aquí.
- Se parece a Spotify, pero no es idéntico. Canciones favoritas no tiene filtros
  de género, no hay botón de descarga y la búsqueda y la ordenación se ven distintas.
- A los menús contextuales les faltan opciones de Spotify, como Jam.
- El panel del artista no muestra conciertos y en los créditos solo aparece el
  artista principal.
- Los cambios del proyecto original no se incorporan automáticamente.

## Compilación

Con Rust 1.98 o posterior y `glew:x64-windows-static` de
[vcpkg](https://vcpkg.io) (define `VCPKG_INSTALLATION_ROOT`):

```powershell
cargo build --release --locked
```

## Contribuir

Las pull requests son bienvenidas. Que sean concretas, explica qué has probado y
ejecuta antes `cargo test`. Las reviso de vez en cuando.

## Créditos y licencia

- [Spotifast](https://github.com/crmne/spotifast) de Carmine Paolino, que hace el
  trabajo difícil.
- [librespot](https://github.com/librespot-org/librespot),
  [egui](https://www.egui.rs), [fastframe](https://fastframe.dev),
  [projectM](https://github.com/projectM-visualizer/projectm) y la tipografía
  [Figtree](https://github.com/erikdkennedy/figtree).

Licencia [MIT](LICENSE), como el original. Los componentes incluidos conservan sus
licencias: consulta [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).
