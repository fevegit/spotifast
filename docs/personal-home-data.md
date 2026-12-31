# Datos y límites de la interfaz personal

La página Inicio usa el historial, listas personalizadas y mezclas disponibles en la sesión, junto con lanzamientos y rankings obtenidos por los clientes existentes. El lector de `made_for_you` consulta dos secciones concretas de Pathfinder y conserva únicamente elementos Playlist. El resultado no contiene el orden completo ni todos los tipos de la portada oficial. El fallback de búsqueda devuelve listas de Spotify y no garantiza personalización. Las respuestas privadas pueden cambiar o fallar.

La ficha de artista reutiliza la consulta de metadatos existente para oyentes mensuales y lee biografía y verificación cuando aparecen en el perfil. No se generan cifras ni biografías ausentes. La interfaz mantiene los recursos y fuentes del cliente nativo.

La Web API pública también limita recomendaciones y listas editoriales para determinadas aplicaciones. Véase [el aviso de Spotify](https://developer.spotify.com/blog/2024-11-27-changes-to-the-web-api) y [la referencia de artistas](https://developer.spotify.com/documentation/web-api/reference/get-an-artist).
