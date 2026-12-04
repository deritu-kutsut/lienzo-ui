//! Built-in tutorial with two tracks (beginners and professionals).
//! It opens by itself the first time Lienzo UI starts; when finished or skipped, the editor remains.
//! The "Tutorial" button in the top bar or F1 reopens it.
//! To add a page, add an element to `BEGINNER` and `PRO` (English) and to `BEGINNER_ES` and `PRO_ES` (Spanish), plus a page in each `assets/tutorial/<code>.json`.
//! The template page names the number of templates: keep it in sync with `model::TEMPLATES` (a test checks it).

use crate::app::{EditorApp, Tab};
use crate::theme::{ACCENT, LINE, MUTED, PANEL, TEXT};
use eframe::egui::{self, Align, Color32, Layout, RichText, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track {
    Beginner,
    Pro,
    /// Working with an AI assistant through the MCP server.
    Mcp,
}

pub struct Page {
    pub title: &'static str,
    pub text: &'static str,
}

/// The feature a page can take you to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Go {
    Templates,
    Elements,
    Images,
    Plugins,
    Community,
    Export,
    History,
    Review,
    Test,
    Accessibility,
}

/// What «Try it» opens on a page (by position: every language has the same pages).
pub fn go(track: Track, page: usize) -> Option<Go> {
    match (track, page) {
        (Track::Beginner, 2) => Some(Go::Templates),
        (Track::Beginner, 3) => Some(Go::Elements),
        (Track::Beginner, 4) | (Track::Beginner, 10) => Some(Go::Images),
        (Track::Beginner, 6) => Some(Go::Test),
        (Track::Beginner, 7..=9) => Some(Go::Export),
        (Track::Beginner, 11) => Some(Go::History),
        (Track::Beginner, 15) => Some(Go::Community),
        (Track::Pro, 1) | (Track::Pro, 9) => Some(Go::Export),
        (Track::Pro, 7) => Some(Go::Review),
        (Track::Pro, 12) => Some(Go::Plugins),
        (Track::Pro, 13) => Some(Go::Community),
        (Track::Pro, 15) => Some(Go::Accessibility),
        _ => None,
    }
}

/// State of the open tutorial.
#[derive(Clone, Copy, Debug)]
pub struct Tutorial {
    pub track: Track,
    pub page: usize,
}

pub const BEGINNER_ES: &[Page] = &[
    Page {
        title: "Bienvenido a Lienzo UI",
        text: "Lienzo UI es un editor visual para diseñar las interfaces de tu juego (menús, HUD, ventanas, inventarios) como en una herramienta de diseño, y llevarlas a tu motor con un clic.\n\nExporta a Unity, Unreal Engine, Godot, Roblox, RPG Maker MV, Visual Novel Maker, RPG in a Box y (experimental) Fortnite, y se lleva bien con Photopea, PhotoCraft, ForgeGUI y los asistentes de IA.\n\nAl terminar este tutorial se abre el editor. Puedes volver cuando quieras con el botón «Tutorial» de la barra superior o con F1. En muchas páginas, «Probar esto» te lleva directo a esa función.",
    },
    Page {
        title: "La pantalla del editor",
        text: "• Arriba: los menús Archivo, Editar, Ver y Lienzo, el botón Probar, el nombre del diseño, Accesibilidad, Revisar, Temas, Tutorial, Guardar, Imagen…, Código… y Exportar.\n• A la izquierda, la barra con Jerarquía (las capas), Elementos, Plantillas, Texto, Imágenes, Plugins y Comunidad.\n• En el centro, el lienzo: la pantalla de tu juego a la resolución de referencia (1920 × 1080 por defecto).\n• A la derecha, el Inspector: las propiedades del elemento seleccionado (posición, anclas, colores, texto…).\n• El menú Editar reúne deshacer, copiar, agrupar y las herramientas de edición (estilo, cuentagotas, ajustes de imagen, historial).",
    },
    Page {
        title: "Empieza con una plantilla",
        text: "Abre Plantillas en la barra izquierda y elige una de las 15: menú principal, HUD, pausa, fin de partida, selección de nivel, inventario, diálogo de personaje, clasificación… Dos de ellas tienen estilo pixel art: HUD RPG pixel art y Menú principal pixel art. Además de esas clásicas, la galería agrupa 312 más por tipo de pantalla (título y menús, estados de juego, estadísticas, información, metajuego, HUD, controles), con tres estilos de cada una (327 en total).\n\n\
Es la forma más rápida de ver cómo se construye una interfaz completa. Todo lo que trae se puede cambiar.\n\n\
Si prefieres empezar de cero, elige «En blanco» o Archivo › Nuevo diseño en blanco.",
    },
    Page {
        title: "Añadir y editar elementos",
        text: "• Arrastra elementos desde Elementos al lienzo: paneles, textos, botones, casillas, sliders, campos de texto, desplegables, listas con scroll e imágenes. En «Componentes listos» hay botones, barras de vida y maná, tarjetas e insignias; en Texto, piezas de HUD como temporizador, monedas o daño.\n\
• Clic selecciona, arrastrar mueve, las esquinas cambian el tamaño y el tirador superior gira.\n\
• Doble clic en un texto para escribir en él.\n\
• Ctrl+Z / Ctrl+Y deshacen y rehacen; Ctrl+D duplica; Supr borra; Ctrl+G agrupa; las flechas mueven 1 px (Shift: 10).\n\
• En el Inspector cambias colores, bordes, sombras, fuentes y las anclas (cómo se adapta el elemento a otras pantallas).",
    },
    Page {
        title: "Imágenes incluidas",
        text: "La pestaña Imágenes de la barra izquierda trae arte listo para usar, sin necesidad de archivos:\n\n• Las etiquetas de arriba filtran por Tus imágenes, Fondos, Marcos, Botones, Iconos, Pixel art y Degradados. El buscador encuentra por nombre o etiqueta.\n• Haz clic en una imagen para añadirla, o arrástrala al lienzo. Los marcos y botones traen su borde 9-slice, así que se estiran sin deformar las esquinas. Los fondos se colocan detrás de todo.\n• La imagen se copia a tu biblioteca la primera vez que la usas y se exporta a Unity con el diseño.\n• Con los sprites de pixel art, marca «Pixel art» en el Inspector del lienzo (sin nada seleccionado) para que se vean nítidos.",
    },
    Page {
        title: "Pantallas verticales",
        text: "Los móviles suelen usarse en vertical. Lienzo UI guarda un segundo diseño para eso, sin tocar el primero:\n\n• Cambia de vista con los botones Paisaje / Retrato de la barra superior.\n• Sin nada seleccionado, abre «Diseño vertical» en el Inspector y pulsa «Crear diseño vertical». Los elementos empiezan donde están en horizontal.\n• En la vista vertical, lo que muevas o redimensiones solo cambia el diseño vertical. Clic derecho en un elemento › «Volver a horizontal» deshace un cambio.\n• La exportación lleva los dos diseños: en Unity el prefab pasa solo al vertical cuando la pantalla es más alta que ancha.\n\nCada plantilla ya trae su propio diseño vertical: aplica una plantilla y pulsa Retrato para verla pensada para móviles (1080 × 1920).",
    },
    Page {
        title: "Probar y exportar a Unity",
        text: "• Probar (F5): el diseño se vuelve interactivo y puedes simular otras pantallas (móvil, 4:3, ultrapanorámica) para ver cómo se adapta.\n\
• Guardar (Ctrl+S): guarda el proyecto .editorgui.json para seguir otro día.\n\
• Revisar: avisa de letra pequeña, poco contraste, botones pequeños para tocar, elementos fuera de la página, nombres repetidos e imágenes que faltan. Junto a cada problema con solución segura hay un botón «Corregir», y «Corregir todos los problemas seguros» los arregla todos en un solo paso de deshacer.\n\
• Exportar a Unity (Ctrl+E): la primera vez elige la carpeta de tu proyecto (la que contiene Assets).\n\n\
En Unity, al volver a la ventana, el diseño aparece como prefab en Assets/EditorGUI/Prefabs. También tienes el menú Tools › Lienzo UI › Import design into scene….",
    },
    Page {
        title: "Exportar a Unreal Engine o Godot",
        text: "El mismo botón Exportar (Ctrl+E) sirve para Unreal Engine y Godot: elige la carpeta del proyecto y Lienzo UI detecta el motor.

• Unreal Engine 5.8: elige la carpeta del .uproject. Lienzo UI escribe el diseño en LienzoUI/ e instala el plugin gratuito UI Canvas. Al abrir el editor de Unreal, se crea un Widget Blueprint (WBP_…) en /Game/UICanvas/Widgets.
• Godot 4: elige la carpeta de project.godot. Lienzo UI escribe una escena de nodos Control y su GDScript en res://lienzo_ui/. Abre el .tscn o instáncialo en tu juego.
• Código… muestra la escena y el script de Godot antes de exportar.

Guías: docs/UNREAL.md y docs/GODOT.md.",
    },
    Page {
        title: "Exportar a Roblox y Fortnite",
        text: "Pulsa Exportar (Ctrl+E) y elige la carpeta del proyecto: el motor se detecta solo.\n\n• Roblox (un proyecto Rojo o una carpeta con un archivo de lugar): obtienes un ScreenGui .rbxmx para insertar en StarterGui, tu propio script de vista y las imágenes. Sube las imágenes y escribe sus ID en images.luau. El diseño vertical se aplica en pantallas altas.\n• Para las traducciones, marca «Ajustar texto al espacio (Roblox)» en los ajustes del lienzo: los textos largos se reducen para caber.\n• Fortnite (UEFN), experimental: código Verse que todavía no se ha compilado en UEFN.\n\nGuías: docs/ROBLOX.md y docs/FORTNITE.md.",
    },
    Page {
        title: "RPG Maker MV, Visual Novel Maker, RPG in a Box",
        text: "• RPG Maker MV: activa el plugin LienzoUI en el Plugin Manager y usa el comando «LienzoUI open Nombre» (menú) o «LienzoUI hud Nombre». El archivo de eventos conecta los controles con interruptores, variables y eventos comunes.\n• Visual Novel Maker: cierra el proyecto antes de exportar; luego edita cualquier script y guarda para que el editor reconstruya el juego. Muéstralo desde un comando Script con LienzoUI.open(\"Nombre\").\n• RPG in a Box: el diseño se convierte en un widget; muéstralo con show_widget(\"nombre\"). Los botones usan el tema de tu juego.\n\nGuarda una copia de tu proyecto. Guías: docs/RPGMAKER.md, docs/VNMAKER.md y docs/RPGINABOX.md.",
    },
    Page {
        title: "Photopea, PhotoCraft y ForgeGUI",
        text: "• Exportar PSD: «Imagen…» y elige PSD. Cada elemento es una capa y la jerarquía se vuelve grupos; los textos se guardan como píxeles.\n• Importar PSD: Archivo › Importar PSD…. Cada capa pasa a ser un elemento de imagen y se conservan los grupos.\n• Paquetes de arte: en Imágenes, «Importar paquete (ZIP)…» o «Importar carpeta…» traen todo lo de una exportación de ForgeGUI (o cualquier paquete de iconos).\n\nGuías: docs/PSD_AND_TOOLS.md y docs/FORGEGUI.md.",
    },
    Page {
        title: "Herramientas de edición",
        text: "• Copiar estilo / pegar estilo: Ctrl+Alt+C y Ctrl+Alt+V.\n• Cuentagotas: pulsa I y haz clic en un color; con Shift va al borde.\n• Historial: Ctrl+H lista tus pasos; haz clic en uno para saltar a él.\n• Ajustar imagen…: brillo, contraste, saturación, tono, voltear, rotar y recortar. La imagen original queda en tu biblioteca.\n• Imagen… (Ctrl+Alt+E): guarda el diseño como PNG, JPEG, WebP, BMP, PDF o PSD.",
    },
    Page {
        title: "Trabaja con asistentes de IA",
        text: "Lienzo UI incluye un servidor MCP (la carpeta mcp) para Claude, Cursor, VS Code y otros asistentes. Pueden crear diseños desde plantillas, editar elementos, revisarlos, sacar capturas y exportar a cualquier motor.\n\n• Otras herramientas traen paquetes de imágenes y archivos PSD, guardan PSD y escriben los ID de imágenes de Roblox.\n• Las exportaciones escriben directo en el proyecto: pide primero una simulación (dry run) y lee la lista.\n\nGuía: docs/MCP.md.",
    },
    Page {
        title: "Importar desde Unity",
        text: "¿Ya tienes una interfaz en Unity? Tráela a Lienzo UI:\n\n• Archivo › Importar desde Unity…\n• Elige un prefab de uGUI (.prefab) o un diseño que Lienzo UI exportó antes (Assets/EditorGUI/Designs/….json).\n• Se abre como un diseño nuevo sin guardar: guárdalo como proyecto para conservarlo.\n• Si algo no se pudo convertir con exactitud, una ventana muestra los avisos, así que nada se pierde en silencio.\n• Si encuentra la carpeta de tu proyecto de Unity, las imágenes del diseño se localizan solas.",
    },
    Page {
        title: "No pierdas tu trabajo",
        text: "• Autoguardado: más o menos cada minuto Lienzo UI guarda una copia de recuperación. Puedes desactivarlo en Accesibilidad › Autoguardado.\n• Si la aplicación se cierra de forma inesperada, la próxima vez pregunta «¿Recuperar el trabajo sin guardar…?». Pulsa Restaurar para recuperarlo o Descartar para olvidarlo. Lo recuperado aún no es un archivo guardado: pulsa Ctrl+S para conservarlo.\n• Ctrl+S sigue guardando tu proyecto como siempre.\n• Deshacer (Ctrl+Z) recuerda hasta 200 pasos (y tiene un límite de memoria). Si se descartan los más antiguos, la barra de estado muestra «Historial recortado».",
    },
    Page {
        title: "Comunidad",
        text: "La pestaña Comunidad de la barra izquierda es un catálogo compartido de plugins, imágenes, fuentes, plantillas, elementos y temas:\n\n• Explorar e instalar no necesita cuenta: busca y pulsa Instalar.\n• Para subir, reportar o dar corazones inicias sesión con GitHub o Google y eliges un nombre público. Sin contraseñas: la app solo guarda ese nombre.\n• Al crear tu perfil aceptas las reglas: nada de malware, odio, plagio ni contenido +18 sin marcar. El texto completo está en docs/TERMS.md y docs/COMMUNITY_GUIDELINES.md.\n• El contenido +18 está oculto salvo que inicies sesión y actives «Mostrar contenido +18».\n• Todo lo que se comparte se revisa antes de publicarse, y puedes reportar lo que incumpla las reglas.\n\nEn fuentes y plugins, pulsa Vista previa para ver un texto de ejemplo, o para leer qué hace un plugin y su código, antes de instalar; no se instala nada. Pulsa Traducir para leer cualquier descripción en tu idioma. Usa un servicio gratuito en línea, solo cuando lo pulsas, y «Ver original» vuelve atrás.",
    },
];

pub const PRO_ES: &[Page] = &[
    Page {
        title: "Qué genera la exportación",
        text: "Todo va a Assets/EditorGUI de tu proyecto:\n\n\
• Designs/<Diseño>.json: el diseño; el importador rehace el prefab cada vez que cambia.\n\
• Editor/EditorGuiImporter.cs: construye el prefab con uGUI + TextMeshPro.\n\
• Prefabs/<Diseño>.prefab: listo para arrastrar a la escena.\n\
• UI Toolkit/<Diseño>.uxml y .uss: la versión para UIDocument.\n\
• Scripts/<Diseño>OnGUI.cs: la versión IMGUI.\n\
• Scripts/<Diseño>ViewBase.cs (se regenera) y <Diseño>View.cs (tuyo: se crea una vez y nunca se sobrescribe).",
    },
    Page {
        title: "Qué recibe cada motor",
        text: "• Unity: Assets/EditorGUI (diseño, importador, prefab, UI Toolkit, IMGUI y scripts de vista).\n• Unreal Engine 5.8: LienzoUI/ y el plugin UI Canvas, que crea un Widget Blueprint.\n• Godot 4: res://lienzo_ui/ con una escena .tscn y GDScript.\n• Roblox: LienzoUI/<Nombre>/ con .rbxmx, Luau e imágenes.\n• Fortnite: código Verse en Content/LienzoUI/ (experimental).\n• RPG Maker MV: data/lienzoui/, img/lienzoui/ y js/plugins/LienzoUI.js.\n• Visual Novel Maker: scripts del juego añadidos en data/.\n• RPG in a Box: widgets/<nombre>.scn.\n\nLos archivos que son tuyos se escriben una vez y nunca se sobrescriben.",
    },
    Page {
        title: "Anclas y escalado",
        text: "El lienzo funciona como un Canvas con Canvas Scaler en modo Scale With Screen Size: referencia, match ancho/alto y fondo se ajustan en el Inspector con nada seleccionado.\n\n\
Cada elemento tiene anclas, pivote y desplazamientos como un RectTransform. Al cambiar la resolución de referencia los elementos siguen sus anclas, igual que en Unity.\n\n\
Usa Probar (F5) con varias pantallas para comprobarlo antes de exportar.",
    },
    Page {
        title: "Diseño vertical al detalle",
        text: "El diseño vertical es una segunda vista del mismo diseño (docs/FORMAT.md › PortraitLayout):\n\n• Tiene su propia resolución de referencia, «Tamaño vertical» (1080 × 1920 por defecto).\n• Los elementos sin excepción conservan su RectTransform horizontal y se reevalúan contra la página vertical: un fondo a pantalla completa se estira, los anclados a la derecha siguen el borde derecho.\n• Solo se guarda lo que cambias en la vista vertical, como excepciones (posición, tamaño, rotación, anclajes, visibilidad, tamaño de fuente, layout). Clic derecho › «Volver a horizontal» quita una.\n• Exportación: el JSON lleva las excepciones y el script generado LienzoOrientationLayout las aplica cuando Screen.width < Screen.height, y de nuevo si cambia el tamaño.\n• «Quitar diseño vertical» borra todas las excepciones.\n\nLas plantillas traen un diseño vertical ya incorporado, guardado como excepciones del horizontal, así que Retrato muestra desde el principio un diseño pensado para móviles.",
    },
    Page {
        title: "Layouts, grupos y listas",
        text: "Un contenedor puede ordenar a sus hijos en horizontal, vertical o cuadrícula (como Horizontal/Vertical/Grid Layout Group), con espaciado y relleno.\n\n\
Las listas con scroll (ScrollView) calculan su contenido solas.\n\n\
Agrupa (Ctrl+G) para mover partes enteras y usa la Jerarquía para reordenar capas: el orden de la lista es el orden de dibujo en Unity.",
    },
    Page {
        title: "9-slice y el paquete incluido",
        text: "Para marcos, botones y paneles que se estiran:\n\n• Selecciona una Imagen y define «9-slice» en «Ajustes de imagen (Unity)»: el borde en píxeles de la imagen original (izquierda, abajo, derecha, arriba), como en el Sprite Editor de Unity. La exportación genera un Sprite 9-slice.\n• «Píxeles por unidad»: 100 mantiene los bordes en su tamaño en píxeles, 200 los reduce a la mitad.\n• El paquete incluido (assets/pack/manifest.json, docs/CONTENT.md) ya define el corte y los píxeles por unidad: los marcos son de 512×512 con corte 96, los botones de 512×192.\n• Usar una imagen la copia a tu biblioteca como pack_<id>.<ext> (oculta en «Tus imágenes»); el exportador la copia a los Sprites de Unity.\n• Las plantillas HUD RPG pixel art y Menú principal pixel art usan el paquete pixel. Activa «Pixel art» para el filtro Point.",
    },
    Page {
        title: "Lógica: código al hacer clic y vistas",
        text: "En Probar, cada elemento puede ejecutar un pequeño script (Rhai) al hacer clic: show(\"Name\"), hide, toggle, set_text, set_color, move_by… Sirve para prototipar flujos sin Unity.\n\n\
En Unity, <Diseño>View.cs hereda de <Diseño>ViewBase con referencias tipadas a cada botón, slider o campo, y eventos de clic y de valor. Pon ahí la lógica del juego: las reexportaciones no la tocan.",
    },
    Page {
        title: "Revisión y correcciones rápidas",
        text: "La ventana Revisar lista errores y avisos; haz clic en uno para seleccionar su elemento. Seis problemas tienen un botón «Corregir» (un paso de deshacer):\n\n• Texto por debajo del tamaño mínimo: se sube al mínimo.\n• Control demasiado pequeño para tocar: se agranda alrededor de su centro.\n• Elemento parcialmente fuera de la página: se mueve dentro, si cabe.\n• Nombre repetido: se añade _2, _3…\n• Imagen que falta: se quita la referencia.\n• Poco contraste: se oscurece o aclara el color del texto.\n\n«Corregir todos los problemas seguros» los aplica en varias pasadas. Problemas como una fuente sin ciertos caracteres no tienen corrección automática. Las correcciones también funcionan en el diseño vertical. Por línea de comandos: lienzo-ui --open archivo --review (código 1 si hay errores).",
    },
    Page {
        title: "Importar desde Unity: prefabs y CLI",
        text: "Archivo › Importar desde Unity… lee un .prefab de uGUI (el YAML de texto de Unity) o un Designs/*.json exportado por Lienzo UI y crea un diseño normal.\n\n• Lo que no se pudo convertir aparece como avisos.\n• Si detecta la carpeta del proyecto de Unity, las imágenes se resuelven contra ella durante esa sesión.\n• Sin ventana: lienzo-ui --import-unity Menu.prefab --save Menu.editorgui.json (también con --review y --export).\n• Proyecto completo: lienzo-ui --import-unity-project MiProyecto --out Importados convierte todos los prefabs de interfaz. Nunca sobrescribe (añade _2) y omite los prefabs sin interfaz.\n• Detalles en docs/UNITY_IMPORT.md.",
    },
    Page {
        title: "Línea de comandos y automatización",
        text: "lienzo-ui --templates                      lista las plantillas\nlienzo-ui --template 0 --save menu.editorgui.json\nlienzo-ui --open menu.editorgui.json --review\nlienzo-ui --open menu.editorgui.json --export <proyecto> [--engine unity|unreal|godot|roblox|fortnite|rpgmaker|vnmaker|rpginabox]\nlienzo-ui --open menu.editorgui.json --export-image menu.psd\nlienzo-ui --import-psd arte.psd --save arte.editorgui.json\nlienzo-ui --import-images paquete.zip\n\nAgrega --dry-run a --export para ver qué cambiaría sin escribir. La exportación de imagen abre una ventana un momento; --export, --save y --review no.",
    },
    Page {
        title: "Servidor MCP y contribuir",
        text: "La carpeta mcp/ trae un servidor MCP sin dependencias (Node 18+) con 20 herramientas: plantillas, crear y editar diseños, revisión, capturas, export_project para todos los motores, import_images, set_roblox_image_ids, import_psd y export_psd.\n\nexport_project escribe directo en el proyecto que indique la IA, sin preguntar en el editor: la aprobación es la de herramientas de tu cliente MCP. Pide que lo llame primero con dry_run: true.\n\nLienzo UI es de código abierto (MIT), hecho en Rust con egui. Lee docs/EXTENDING.md y CONTRIBUTING.md para añadir cosas o enviar cambios.",
    },
    Page {
        title: "Pixel art",
        text: "Con nada seleccionado, marca «Pixel art» en el Inspector del lienzo:\n\n\
• Las imágenes se dibujan sin suavizado (vecino más cercano).\n\
• Posiciones y tamaños se ajustan a píxeles enteros al soltar.\n\
• En Unity: Canvas «Pixel Perfect» y sprites con filtro Point, sin compresión ni mipmaps.\n\n\
Consejo: usa tamaños múltiplos exactos de tus sprites (16 px → 32, 48, 64…) para que cada píxel se vea igual.",
    },
    Page {
        title: "Plugins",
        text: "La pestaña Plugins de la barra izquierda lista los complementos instalados. Un plugin es una carpeta con plugin.json que puede añadir:\n\n\
• Comandos: scripts Rhai que reciben el diseño y lo devuelven modificado (se deshacen con Ctrl+Z).\n\
• Exportadores: scripts que generan archivos nuevos (por ejemplo, un CSV con todos los textos).\n\
• Plantillas: diseños listos para usar.\n\n\
Los scripts corren aislados, sin acceso a archivos ni red. «Abrir carpeta» lleva a tu carpeta de plugins; la guía está en docs/PLUGINS.md.",
    },
    Page {
        title: "Comunidad: plugins, fuentes y normas",
        text: "En la pestaña Comunidad, Instalar añade contenido compartido con un clic: plugins, fuentes, imágenes, plantillas, elementos y temas.\n\n• Un plugin de la comunidad va a una carpeta llamada community-<nombre>-<hash>. Se escribe primero en una carpeta temporal, así que una instalación interrumpida nunca deja un plugin a medias. Aparece en la pestaña Plugins.\n• Sus scripts son los mismos Rhai: aislados, sin acceso a archivos ni red y con límites de operaciones, tiempo y memoria (docs/PLUGINS.md).\n• Una fuente instalada se añade a la pestaña Texto y se exporta a Unity con el diseño.\n• Las descargas se comprueban con la huella SHA-256 publicada; si no coincide, no se instala nada.\n• Para publicar inicias sesión (GitHub o Google), eliges un nombre público y aceptas las reglas. Todo se revisa antes y el contenido +18 debe marcarse. Ver docs/TERMS.md, docs/COMMUNITY_GUIDELINES.md y docs/PRIVACY.md.\n\nVista previa muestra una fuente con texto de ejemplo, o los comandos, exportadores, archivos y el código fuente de un plugin (solo lectura), antes de instalar; no se instala nada ni se cuenta una descarga. Traducir envía solo esa descripción al servicio gratuito MyMemory cuando lo pulsas (docs/PRIVACY.md).",
    },
    Page {
        title: "Autoguardado, recuperación y deshacer",
        text: "• Más o menos cada minuto, mientras editas, el diseño completo (con el diseño vertical) se escribe en la carpeta de recuperación de la app. Nunca en modo Probar. Se conservan como máximo 10 recuperaciones.\n• Al iniciar, si hay una recuperación más reciente que el archivo del proyecto, se ofrece: Restaurar o Descartar. Tras un Guardar normal ya no hace falta.\n• Se puede desactivar en Accesibilidad › Autoguardado.\n• El historial de deshacer está limitado a 200 pasos y unos 64 MB. Cuando se descartan los pasos más antiguos, la barra de estado muestra «Historial recortado».\n• Cada comando de plugin y cada Corregir de la ventana Revisar es un solo paso de deshacer.",
    },
    Page {
        title: "Accesibilidad e idiomas",
        text: "El botón «Accesibilidad» de la barra superior permite:\n\n\
• Cambiar el idioma de la interfaz (español, inglés, portugués, francés, alemán, italiano, ruso, chino, japonés o coreano).\n\
• Agrandar la interfaz hasta el 250 % (también con Ctrl+Alt+= y Ctrl+Alt+-).\n\
• Activar alto contraste: texto blanco y bordes marcados.\n\
• Reducir el movimiento: sin animaciones.\n\n\
Los idiomas son archivos assets/i18n/<código>.tsv: para añadir uno basta con copiar es.tsv y traducir la copia.",
    },
];

pub const BEGINNER: &[Page] = &[
    Page {
        title: "Welcome to Lienzo UI",
        text: "Lienzo UI is a visual editor to design your game's interfaces (menus, HUDs, windows, inventories) like in a design tool, and bring them into your engine in one click.\n\nIt exports to Unity, Unreal Engine, Godot, Roblox, RPG Maker MV, Visual Novel Maker, RPG in a Box and (experimental) Fortnite, and it works with Photopea, PhotoCraft, ForgeGUI and AI assistants.\n\nWhen you finish this tutorial the editor opens. Come back any time with the “Tutorial” button in the top bar or F1. On many pages, “Try it” takes you straight to that feature.",
    },
    Page {
        title: "The editor screen",
        text: "• Top: the File, Edit, View and Canvas menus, the Test button, the design name, Accessibility, Review, Themes, Tutorial, Save, Image…, Code… and Export.\n• Left: the bar with Hierarchy (layers), Elements, Templates, Text, Images, Plugins and Community.\n• Center: the canvas, your game screen at the reference resolution (1920 × 1080 by default).\n• Right: the Inspector, with the properties of the selected element (position, anchors, colors, text…).\n• The Edit menu holds undo, copy, grouping and the editing tools (style, eyedropper, picture adjustments, history).",
    },
    Page {
        title: "Start from a template",
        text: "Open Templates in the left bar and pick one of the 15: main menu, HUD, pause, game over, level select, inventory, character dialogue, leaderboard… Two of them are in pixel art style: Pixel RPG HUD and Pixel main menu. Besides those classics, the gallery groups 312 more by kind of screen (title and menus, game states, stats, information, meta-game, HUD, controls), three styles for each (327 in all).\n\n\
It is the fastest way to see how a complete interface is built. Everything in it can be changed.\n\n\
To start from scratch, choose “Blank” or File › New blank design.",
    },
    Page {
        title: "Add and edit elements",
        text: "• Drag elements from Elements onto the canvas: panels, texts, buttons, toggles, sliders, input fields, dropdowns, scroll lists and images. “Ready-made components” has buttons, health and mana bars, cards and badges; Text has HUD pieces such as timer, coins or damage.\n\
• Click selects, drag moves, corners resize and the top handle rotates.\n\
• Double-click a text to type in it.\n\
• Ctrl+Z / Ctrl+Y undo and redo; Ctrl+D duplicates; Del deletes; Ctrl+G groups; arrows move 1 px (Shift: 10).\n\
• In the Inspector you change colors, borders, shadows, fonts and the anchors (how the element adapts to other screens).",
    },
    Page {
        title: "Built-in images",
        text: "The Images tab in the left bar includes ready-made art, no files needed:\n\n• The chips at the top filter by Your images, Backgrounds, Frames, Buttons, Icons, Pixel art and Gradients. The search box finds items by name or tag.\n• Click an item to add it, or drag it onto the canvas. Frames and buttons come with their 9-slice border, so they stretch without distorting the corners. Backgrounds go behind everything else.\n• The picture is copied to your library the first time you use it, and it is exported to Unity with the design.\n• With the pixel art sprites, tick “Pixel art” in the canvas Inspector (nothing selected) so they stay crisp.",
    },
    Page {
        title: "Vertical (portrait) screens",
        text: "Phones are often held upright. Lienzo UI keeps a second layout for that, without touching the first one:\n\n• Switch the view with the Landscape / Portrait buttons in the top bar.\n• With nothing selected, open “Portrait layout” in the Inspector and press “Create portrait layout”. Elements start where they are in landscape.\n• In Portrait view, whatever you move or resize changes only the portrait layout. Right-click an element › “Reset to landscape” to undo one change.\n• The export carries both layouts: in Unity the prefab switches to the vertical one by itself when the screen is taller than it is wide.\n\nEvery template already comes with its own portrait layout: apply a template, then press Portrait to see it laid out for phones (1080 × 1920).",
    },
    Page {
        title: "Test and export to Unity",
        text: "• Test (F5): the design becomes interactive and you can simulate other screens (phone, 4:3, ultrawide) to see how it adapts.\n\
• Save (Ctrl+S): saves the .editorgui.json project to keep working later.\n\
• Review: warns about small text, low contrast, buttons too small to tap, elements outside the page, repeated names and missing images. Next to each problem with a safe solution there is a “Fix” button, and “Fix all safe issues” applies them all in one undo step.\n\
• Export to Unity (Ctrl+E): the first time, choose your project folder (the one that contains Assets).\n\n\
Back in Unity, when you return to the window, the design appears as a prefab in Assets/EditorGUI/Prefabs. There is also the menu Tools › Lienzo UI › Import design into scene….",
    },
    Page {
        title: "Export to Unreal Engine or Godot",
        text: "The same Export button (Ctrl+E) works with Unreal Engine and Godot: choose the project folder and Lienzo UI detects the engine.

• Unreal Engine 5.8: choose the folder with the .uproject. Lienzo UI writes the design to LienzoUI/ and installs the free UI Canvas plugin. When the Unreal editor opens, it creates a Widget Blueprint (WBP_…) in /Game/UICanvas/Widgets.
• Godot 4: choose the folder with project.godot. Lienzo UI writes a scene of Control nodes and its GDScript to res://lienzo_ui/. Open the .tscn or instance it in your game.
• Code… shows the Godot scene and script before exporting.

Guides: docs/UNREAL.md and docs/GODOT.md.",
    },
    Page {
        title: "Export to Roblox and Fortnite",
        text: "Press Export (Ctrl+E) and choose the project folder: the engine is detected.\n\n• Roblox (a Rojo project or a folder with a place file): you get a .rbxmx ScreenGui to insert into StarterGui, your own View script and the pictures. Upload the pictures and write their ids in images.luau. The portrait layout is applied on tall screens.\n• For translations, tick “Fit text to its box (Roblox)” in the canvas settings: longer texts shrink to fit.\n• Fortnite (UEFN), experimental: Verse UI code that has not been compiled in UEFN yet.\n\nGuides: docs/ROBLOX.md and docs/FORTNITE.md.",
    },
    Page {
        title: "RPG Maker MV, Visual Novel Maker, RPG in a Box",
        text: "• RPG Maker MV: turn on the LienzoUI plugin in the Plugin Manager and use the plugin command “LienzoUI open Name” (menu) or “LienzoUI hud Name”. The events file connects controls to switches, variables and common events.\n• Visual Novel Maker: close the project before exporting; then edit any script and save so the editor rebuilds the game. Show it from a Script command with LienzoUI.open(\"Name\").\n• RPG in a Box: the design becomes a widget; show it with show_widget(\"name\"). Buttons use the theme of your game.\n\nKeep a copy of your project. Guides: docs/RPGMAKER.md, docs/VNMAKER.md and docs/RPGINABOX.md.",
    },
    Page {
        title: "Photopea, PhotoCraft and ForgeGUI",
        text: "• PSD out: “Image…” and choose PSD. Each element is a layer and the hierarchy becomes groups; texts are saved as pixels.\n• PSD in: File › Import PSD…. Each layer becomes a picture element, groups are kept.\n• Art packs: in Images, “Import pack (ZIP)…” or “Import folder…” bring in everything a ForgeGUI export (or any icon pack) holds.\n\nGuides: docs/PSD_AND_TOOLS.md and docs/FORGEGUI.md.",
    },
    Page {
        title: "Editing tools",
        text: "• Copy style / paste style: Ctrl+Alt+C and Ctrl+Alt+V.\n• Eyedropper: press I and click a colour; with Shift it goes to the border.\n• History: Ctrl+H lists your steps; click one to jump to it.\n• Adjust picture…: brightness, contrast, saturation, hue, flip, rotate and trim. Your original picture stays in the library.\n• Image… (Ctrl+Alt+E): save the design as PNG, JPEG, WebP, BMP, PDF or PSD.",
    },
    Page {
        title: "Work with AI assistants",
        text: "Lienzo UI includes an MCP server (the mcp folder) for Claude, Cursor, VS Code and other assistants. They can create designs from templates, edit elements, review them, take screenshots and export to any engine.\n\n• Extra tools bring in image packs and PSD files, save PSD files and write Roblox picture ids.\n• Exports write straight into the project: ask for a dry run first and read the list.\n\nGuide: docs/MCP.md.",
    },
    Page {
        title: "Import from Unity",
        text: "Already have an interface in Unity? Bring it into Lienzo UI:\n\n• File › Import from Unity…\n• Choose a uGUI prefab (.prefab) or a design that Lienzo UI exported before (Assets/EditorGUI/Designs/….json).\n• It opens as a new, unsaved design: save it as a project to keep it.\n• If something could not be converted exactly, a window lists the warnings, so nothing is lost silently.\n• If it finds your Unity project folder, the images of the design are found automatically.",
    },
    Page {
        title: "Never lose your work",
        text: "• Autosave: about every minute Lienzo UI saves a recovery copy. You can turn it off in Accessibility › Autosave.\n• If the app closes unexpectedly, the next time it asks “Recover unsaved work…?”. Press Restore to get it back or Discard to drop it. Recovered work is not a saved file yet: press Ctrl+S to keep it.\n• Ctrl+S still saves your project as usual.\n• Undo (Ctrl+Z) remembers up to 200 steps (and a memory limit). If the oldest ones are dropped, the status bar says “History trimmed”.",
    },
    Page {
        title: "Community",
        text: "The Community tab in the left bar is a shared catalog of plugins, images, fonts, templates, elements and themes:\n\n• Browsing and installing needs no account: search and press Install.\n• To upload, report or give hearts you sign in with GitHub or Google and choose a public name. No passwords: the app only keeps that name.\n• When you create your profile you accept the rules: no malware, hate, plagiarism or unmarked 18+ content. The full text is in docs/TERMS.md and docs/COMMUNITY_GUIDELINES.md.\n• 18+ content is hidden unless you sign in and turn on “Show 18+ content”.\n• Everything shared is reviewed before it is published, and you can report anything that breaks the rules.\n\nOn fonts and plugins, press Preview to see sample text, or to read what a plugin does and its code, before installing; nothing is installed. Press Translate to read any description in your language. It uses a free online service, only when you press it, and “Show original” goes back.",
    },
];

pub const PRO: &[Page] = &[
    Page {
        title: "What the export generates",
        text: "Everything goes to Assets/EditorGUI in your project:\n\n\
• Designs/<Design>.json: the design; the importer rebuilds the prefab whenever it changes.\n\
• Editor/EditorGuiImporter.cs: builds the prefab with uGUI + TextMeshPro.\n\
• Prefabs/<Design>.prefab: ready to drop into a scene.\n\
• UI Toolkit/<Design>.uxml and .uss: the UIDocument version.\n\
• Scripts/<Design>OnGUI.cs: the IMGUI version.\n\
• Scripts/<Design>ViewBase.cs (regenerated) and <Design>View.cs (yours: created once, never overwritten).",
    },
    Page {
        title: "What each engine receives",
        text: "• Unity: Assets/EditorGUI (design, importer, prefab, UI Toolkit, IMGUI and view scripts).\n• Unreal Engine 5.8: LienzoUI/ plus the UI Canvas plugin, which builds a Widget Blueprint.\n• Godot 4: res://lienzo_ui/ with a .tscn scene and GDScript.\n• Roblox: LienzoUI/<Name>/ with .rbxmx, Luau and images.\n• Fortnite: Verse code in Content/LienzoUI/ (experimental).\n• RPG Maker MV: data/lienzoui/, img/lienzoui/ and js/plugins/LienzoUI.js.\n• Visual Novel Maker: game scripts added to data/.\n• RPG in a Box: widgets/<name>.scn.\n\nFiles that are yours are written once and never overwritten.",
    },
    Page {
        title: "Anchors and scaling",
        text: "The canvas works like a Canvas with a Canvas Scaler in Scale With Screen Size mode: reference resolution, width/height match and background are set in the Inspector with nothing selected.\n\n\
Each element has anchors, pivot and offsets like a RectTransform. When the reference resolution changes, elements follow their anchors, just like in Unity.\n\n\
Use Test (F5) with several screens before exporting.",
    },
    Page {
        title: "Portrait layout in detail",
        text: "The portrait layout is a second view of the same design (docs/FORMAT.md › PortraitLayout):\n\n• It has its own reference resolution, “Portrait size” (1080 × 1920 by default).\n• Elements without an override keep their landscape RectTransform and are re-evaluated against the portrait page: a full-page background stretches, right-anchored elements follow the right edge.\n• Only what you change in Portrait view is stored, as overrides (position, size, rotation, anchors, visibility, font size, layout). Right-click › “Reset to landscape” removes one.\n• Export: the JSON carries the overrides and the generated LienzoOrientationLayout script applies them when Screen.width < Screen.height, and again when the size changes.\n• “Remove portrait layout” deletes every override.\n\nTemplates ship with a portrait layout already built in, stored as overrides of the landscape one, so Portrait shows a layout designed for phones from the start.",
    },
    Page {
        title: "Layouts, groups and lists",
        text: "A container can arrange its children horizontally, vertically or in a grid (like Horizontal/Vertical/Grid Layout Group), with spacing and padding.\n\n\
Scroll lists (ScrollView) compute their content automatically.\n\n\
Group (Ctrl+G) to move whole parts and use the Hierarchy to reorder layers: the list order is the drawing order in Unity.",
    },
    Page {
        title: "9-slice and the built-in pack",
        text: "For frames, buttons and panels that stretch:\n\n• Select an Image and set “9-slice” in “Image settings (Unity)”: the border in source-image pixels (left, bottom, right, top), like Unity's Sprite Editor. The export generates a 9-slice Sprite.\n• “Pixels per unit”: 100 keeps the borders at their pixel size, 200 makes them half as big.\n• The built-in pack (assets/pack/manifest.json, docs/CONTENT.md) already sets slice and pixels per unit: frames are 512×512 with slice 96, buttons 512×192.\n• Using an item copies it to your library as pack_<id>.<ext> (hidden from “Your images”); the exporter copies it to the Unity Sprites.\n• The templates Pixel RPG HUD and Pixel main menu use the pixel pack. Turn on “Pixel art” for Point filtering.",
    },
    Page {
        title: "Logic: click scripts and views",
        text: "In Test mode each element can run a small Rhai script on click: show(\"Name\"), hide, toggle, set_text, set_color, move_by… Useful to prototype flows without Unity.\n\n\
In Unity, <Design>View.cs inherits from <Design>ViewBase with typed references to every button, slider or field, and click and value events. Put your game logic there: re-exports never touch it.",
    },
    Page {
        title: "Review and quick fixes",
        text: "The Review window lists errors and warnings; click one to select its element. Six problems have a “Fix” button (one undo step):\n\n• Text below the minimum size: raised to the minimum.\n• Control too small to tap: enlarged around its center.\n• Element partly outside the page: moved inside, if it fits.\n• Repeated name: _2, _3… is appended.\n• Missing image: the reference is removed.\n• Low contrast: the text color is darkened or lightened.\n\n“Fix all safe issues” applies them in a few passes. Problems such as a font that lacks characters have no automatic fix. Fixes also work in the portrait layout. From the command line: lienzo-ui --open file --review (exit code 1 on errors).",
    },
    Page {
        title: "Import from Unity: prefabs and CLI",
        text: "File › Import from Unity… reads a uGUI .prefab (Unity's text YAML) or a Designs/*.json exported by Lienzo UI and creates an ordinary design.\n\n• What could not be mapped is listed as warnings.\n• When it detects the Unity project folder, images resolve against it for that session.\n• Headless: lienzo-ui --import-unity Menu.prefab --save Menu.editorgui.json (also with --review and --export).\n• Whole project: lienzo-ui --import-unity-project MyProject --out Imported converts every UI prefab. It never overwrites (it adds _2) and skips prefabs without UI.\n• Details in docs/UNITY_IMPORT.md.",
    },
    Page {
        title: "Command line and automation",
        text: "lienzo-ui --templates                      lists the templates\nlienzo-ui --template 0 --save menu.editorgui.json\nlienzo-ui --open menu.editorgui.json --review\nlienzo-ui --open menu.editorgui.json --export <project> [--engine unity|unreal|godot|roblox|fortnite|rpgmaker|vnmaker|rpginabox]\nlienzo-ui --open menu.editorgui.json --export-image menu.psd\nlienzo-ui --import-psd art.psd --save art.editorgui.json\nlienzo-ui --import-images pack.zip\n\nAdd --dry-run to --export to list what would change without writing. Image export opens a window for a moment; --export, --save and --review do not.",
    },
    Page {
        title: "MCP server and contributing",
        text: "The mcp/ folder ships a dependency-free MCP server (Node 18+) with 20 tools: templates, creating and editing designs, review, screenshots, export_project for every engine, import_images, set_roblox_image_ids, import_psd and export_psd.\n\nexport_project writes straight into the project the AI names, with no prompt in the editor: the approval is your MCP client's tool approval. Ask the AI to call it with dry_run: true first.\n\nLienzo UI is open source (MIT), written in Rust with egui. Read docs/EXTENDING.md and CONTRIBUTING.md to add things or send changes.",
    },
    Page {
        title: "Pixel art",
        text: "With nothing selected, tick “Pixel art” in the canvas Inspector:\n\n\
• Images are drawn without smoothing (nearest neighbor).\n\
• Positions and sizes snap to whole pixels when you release.\n\
• In Unity: Canvas “Pixel Perfect” and sprites with Point filter, no compression or mipmaps.\n\n\
Tip: use exact multiples of your sprite size (16 px → 32, 48, 64…) so every pixel looks the same.",
    },
    Page {
        title: "Plugins",
        text: "The Plugins tab in the left bar lists the installed add-ons. A plugin is a folder with a plugin.json that can add:\n\n\
• Commands: Rhai scripts that receive the design and return it modified (undo with Ctrl+Z).\n\
• Exporters: scripts that generate new files (for example, a CSV with every text).\n\
• Templates: ready-made designs.\n\n\
Scripts run sandboxed, without file or network access. “Open folder” takes you to your plugins folder; the guide is docs/PLUGINS.md.",
    },
    Page {
        title: "Community: plugins, fonts and rules",
        text: "In the Community tab, Install adds shared content with one click: plugins, fonts, images, templates, elements and themes.\n\n• A community plugin goes to a folder named community-<name>-<hash>. It is written to a temporary folder first, so an interrupted install never leaves half a plugin. It shows up in the Plugins tab.\n• Its scripts are the same Rhai scripts: sandboxed, with no file or network access and limits on operations, time and memory (docs/PLUGINS.md).\n• An installed font is added to the Text tab and exported to Unity with the design.\n• Downloads are checked against the published SHA-256 fingerprint; if it does not match, nothing is installed.\n• To publish you sign in (GitHub or Google), choose a public name and accept the rules. Everything is reviewed first and 18+ content must be marked. See docs/TERMS.md, docs/COMMUNITY_GUIDELINES.md and docs/PRIVACY.md.\n\nPreview shows a font with sample text, or a plugin’s commands, exporters, files and source code (read-only), before you install; nothing is installed and no download is counted. Translate sends only that description to the free MyMemory service when you press it (docs/PRIVACY.md).",
    },
    Page {
        title: "Autosave, recovery and undo",
        text: "• About every minute, while you edit, the full design (portrait layout included) is written to the app's recovery folder. Never in Test mode. At most 10 recoveries are kept.\n• At startup, a recovery newer than the project file is offered: Restore or Discard. After a normal Save it is no longer needed.\n• It can be turned off in Accessibility › Autosave.\n• The undo history is bounded to 200 steps and about 64 MB. When the oldest steps are dropped the status bar says “History trimmed”.\n• Each plugin command and each Fix from the Review window is one undo step.",
    },
    Page {
        title: "Accessibility and languages",
        text: "The “Accessibility” button in the top bar lets you:\n\n\
• Change the interface language (English, Spanish, Portuguese, French, German, Italian, Russian, Chinese, Japanese or Korean).\n\
• Enlarge the interface up to 250 % (also Ctrl+Alt+= and Ctrl+Alt+-).\n\
• Turn on high contrast: white text and strong borders.\n\
• Reduce motion: no animations.\n\n\
Languages are assets/i18n/<code>.tsv files: to add one, copy es.tsv and translate the copy.",
    },
];

pub const MCP_ES: &[Page] = &[
    Page {
        title: "Tu asistente de IA, dentro de Lienzo UI",
        text: "Lienzo UI incluye un servidor MCP: un pequeño programa que permite que un asistente como Claude, Cursor, VS Code o Windsurf trabaje contigo en tus diseños.\n\nPuede crear diseños desde plantillas, cambiar elementos, revisarlos, sacar capturas y exportar a cualquier motor.\n\nSolo necesitas Node.js 18 o más nuevo. Las páginas siguientes lo conectan paso a paso; cada una tiene un botón para copiar lo necesario.",
    },
    Page {
        title: "Paso 1: conectar Claude Code",
        text: "Abre una terminal, pega el comando de abajo y pulsa Enter. Registra el servidor con el nombre «lienzo-ui».\n\nDespués abre Claude Code y escribe /mcp para comprobar que está conectado.",
    },
    Page {
        title: "Paso 2: o conectar otra app",
        text: "Claude Desktop, Cursor y Windsurf usan un archivo de ajustes JSON (claude_desktop_config.json, .cursor/mcp.json…). Agrega el bloque de abajo, guarda y reinicia la app.\n\nVS Code usa .vscode/mcp.json con «servers» en lugar de «mcpServers» y \"type\": \"stdio\".",
    },
    Page {
        title: "Paso 3: tu primer diseño",
        text: "Copia este pedido y pégalo en el chat de tu asistente:\n\n» Llama a lienzo_info y crea un diseño llamado Tienda desde una plantilla, con un título, tres tarjetas de objetos y un botón Comprar. Muéstrame una captura.\n\nLos diseños se guardan en la carpeta designs del servidor; ábrelos en Lienzo UI con Archivo › Abrir.",
    },
    Page {
        title: "Paso 4: afinar y revisar",
        text: "Pide los cambios con tus palabras. Por ejemplo:\n\n» Haz el botón Comprar más grande y verde, luego usa review_design en Tienda y corrige cada problema que informe.\n\nLa revisión comprueba letra pequeña, poco contraste, botones pequeños para tocar, elementos fuera de la página e imágenes que faltan.",
    },
    Page {
        title: "Paso 5: exportar sin riesgos",
        text: "Exportar escribe directo en el proyecto de tu juego: la única confirmación es la que pide tu asistente. Empieza siempre con una simulación:\n\n» Exporta Tienda a mi proyecto en C:\\Juegos\\MiJuego con dry_run true, muéstrame la lista de archivos y espera mi visto bueno antes de exportar.\n\nUsa control de versiones en tu proyecto para poder deshacer cualquier exportación.",
    },
    Page {
        title: "Paso 6: arte, PSD y Roblox",
        text: "El servidor también trae arte y archivos:\n\n» Importa las imágenes de C:\\Descargas\\iconos.zip y usa el icono de moneda en Tienda.\n» Crea un diseño a partir de C:\\Arte\\menu.psd.\n» Guarda Tienda como PSD.\n» Escribe estos ID de imágenes de Roblox en el diseño Tienda exportado y exporta otra vez.\n\nTodas las herramientas y sus parámetros están en docs/MCP.md.",
    },
];

pub const MCP: &[Page] = &[
    Page {
        title: "Your AI assistant, inside Lienzo UI",
        text: "Lienzo UI includes an MCP server: a small program that lets an assistant such as Claude, Cursor, VS Code or Windsurf work on your designs with you.\n\nIt can create designs from templates, change elements, review them, take screenshots and export to any engine.\n\nYou only need Node.js 18 or newer. The next pages connect it step by step; each one has a button to copy what you need.",
    },
    Page {
        title: "Step 1: connect Claude Code",
        text: "Open a terminal, paste the command below and press Enter. It registers the server under the name “lienzo-ui”.\n\nThen start Claude Code and type /mcp to check that it is connected.",
    },
    Page {
        title: "Step 2: or connect another app",
        text: "Claude Desktop, Cursor and Windsurf use a JSON settings file (claude_desktop_config.json, .cursor/mcp.json…). Add the block below, save and restart the app.\n\nVS Code uses .vscode/mcp.json with “servers” instead of “mcpServers” and \"type\": \"stdio\".",
    },
    Page {
        title: "Step 3: your first design",
        text: "Copy this request and paste it into the chat of your assistant:\n\n» Call lienzo_info, then create a design called Shop from a template, with a title, three item cards and a Buy button. Show me a screenshot.\n\nDesigns are saved in the server's designs folder; open them in Lienzo UI with File › Open.",
    },
    Page {
        title: "Step 4: refine and review",
        text: "Ask for changes in your own words. For example:\n\n» Make the Buy button bigger and green, then run review_design on Shop and fix every problem it reports.\n\nThe review checks small text, low contrast, small touch targets, elements outside the page and missing images.",
    },
    Page {
        title: "Step 5: export safely",
        text: "Exporting writes straight into your game project: the only confirmation is the one your assistant asks for. Always start with a dry run:\n\n» Export Shop to my project at C:\\Games\\MyGame with dry_run true, show me the list of files and wait for my OK before exporting.\n\nUse version control on your project so any export can be undone.",
    },
    Page {
        title: "Step 6: art, PSD and Roblox",
        text: "The server also brings in art and files:\n\n» Import the pictures of C:\\Downloads\\icons.zip and use the coin icon in Shop.\n» Create a design from C:\\Art\\menu.psd.\n» Save Shop as a PSD.\n» Write these Roblox asset ids into the exported Shop design and export again.\n\nAll the tools and their parameters are in docs/MCP.md.",
    },
];

/// What a page of the AI track offers to copy: (shown below the text, copied to the clipboard).
pub fn snippet(track: Track, page: usize, text: &str) -> Option<(Option<String>, String)> {
    if track != Track::Mcp {
        return None;
    }
    let server = server_path();
    match page {
        1 => {
            let c = format!("claude mcp add lienzo-ui -- node \"{}\"", server);
            Some((Some(c.clone()), c))
        }
        2 => {
            let value = serde_json::json!({ "mcpServers": { "lienzo-ui": { "command": "node", "args": [server] } } });
            let c = serde_json::to_string_pretty(&value).unwrap_or_default();
            Some((Some(c.clone()), c))
        }
        // the requests written in the page, ready to paste into the chat
        _ => {
            let lines: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("» ")).collect();
            (!lines.is_empty()).then(|| (None, lines.join("\n")))
        }
    }
}

/// Where the MCP server of this copy of the app is (next to the program in the download).
fn server_path() -> String {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf()));
    let found = beside.and_then(|dir| {
        ["mcp", "app/mcp", "../../mcp"].iter().map(|sub| dir.join(sub).join("lienzo-ui-mcp.mjs")).find(|p| p.is_file())
    });
    match found.and_then(|p| p.canonicalize().ok()) {
        Some(p) => p.to_string_lossy().trim_start_matches(r"\\?\").replace('\\', "/"),
        None => "PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs".into(),
    }
}

/// Tutorials for the other languages: `assets/tutorial/<code>.json` with the same pages as `BEGINNER` and `PRO`.
const TUTORIALS: &[(&str, &str)] = &[
    ("pt", include_str!("../assets/tutorial/pt.json")),
    ("fr", include_str!("../assets/tutorial/fr.json")),
    ("de", include_str!("../assets/tutorial/de.json")),
    ("it", include_str!("../assets/tutorial/it.json")),
    ("ru", include_str!("../assets/tutorial/ru.json")),
    ("zh", include_str!("../assets/tutorial/zh.json")),
    ("ja", include_str!("../assets/tutorial/ja.json")),
    ("ko", include_str!("../assets/tutorial/ko.json")),
];

/// Tutorial files. Files with the old Spanish keys (`novato`, `profesional`, `titulo`, `texto`) still load through the aliases.
#[derive(serde::Deserialize)]
struct PageJson {
    #[serde(alias = "titulo")]
    title: String,
    #[serde(alias = "texto")]
    text: String,
}

#[derive(serde::Deserialize)]
struct TutorialJson {
    #[serde(alias = "novato")]
    beginner: Vec<PageJson>,
    #[serde(alias = "profesional")]
    pro: Vec<PageJson>,
    #[serde(default)]
    mcp: Vec<PageJson>,
}

type Tracks = (&'static [Page], &'static [Page], &'static [Page]);

/// Read only once; a malformed or incomplete file is ignored (English is used).
static OTHERS: std::sync::LazyLock<std::collections::HashMap<&'static str, Tracks>> = std::sync::LazyLock::new(|| {
    let leak = |v: Vec<PageJson>| -> &'static [Page] {
        Box::leak(v.into_iter().map(|p| Page { title: Box::leak(p.title.into_boxed_str()), text: Box::leak(p.text.into_boxed_str()) }).collect::<Vec<_>>().into_boxed_slice())
    };
    TUTORIALS
        .iter()
        .filter_map(|(code, json)| {
            let t: TutorialJson = serde_json::from_str(json).ok()?;
            (t.beginner.len() == BEGINNER_ES.len() && t.pro.len() == PRO_ES.len()).then(|| {
                let mcp = if t.mcp.len() == MCP.len() { leak(t.mcp) } else { MCP };
                (*code, (leak(t.beginner), leak(t.pro), mcp))
            })
        })
        .collect()
});

pub fn pages(p: Track) -> &'static [Page] {
    let (beginner, pro, mcp) = match crate::i18n::code() {
        "es" => (BEGINNER_ES, PRO_ES, MCP_ES),
        code => OTHERS.get(code).copied().unwrap_or((BEGINNER, PRO, MCP)),
    };
    match p {
        Track::Beginner => beginner,
        Track::Pro => pro,
        Track::Mcp => mcp,
    }
}

impl EditorApp {
    /// «Try it»: leaves the tutorial and opens that feature; F1 comes back to the same page.
    fn tutorial_try(&mut self, to: Go) {
        let at = self.tutorial;
        self.close_tutorial();
        self.tutorial_resume = at;
        let tab = |a: &mut EditorApp, t| {
            a.tab = t;
            a.drawer_open = true;
        };
        match to {
            Go::Templates => tab(self, Tab::Templates),
            Go::Elements => tab(self, Tab::Elements),
            Go::Images => tab(self, Tab::Images),
            Go::Plugins => tab(self, Tab::Plugins),
            Go::Community => tab(self, Tab::Community),
            Go::Export => self.export_open = true,
            Go::History => self.tools.history_open = true,
            Go::Review => self.review_open = true,
            Go::Test => self.set_preview(true),
            Go::Accessibility => self.accessibility_open = true,
        }
    }

    /// F1 / the Tutorial button: back to the page «Try it» left, else from the start.
    pub fn reopen_tutorial(&mut self, track: Track) {
        match self.tutorial_resume.take() {
            Some(at) => self.tutorial = Some(at),
            None => self.open_tutorial(track),
        }
    }

    pub fn open_tutorial(&mut self, track: Track) {
        self.tutorial = Some(Tutorial { track, page: 0 });
    }

    /// Closes the tutorial (the editor remains) and remembers it so it does not open by itself next time.
    pub fn close_tutorial(&mut self) {
        self.tutorial = None;
        if !self.settings.tutorial_seen {
            self.settings.tutorial_seen = true;
            self.settings.save();
        }
    }

    /// Next page; on the last one, closes the tutorial and leaves the editor.
    pub fn advance_tutorial(&mut self) {
        if let Some(t) = &mut self.tutorial {
            if t.page + 1 < pages(t.track).len() {
                t.page += 1;
            } else {
                self.close_tutorial();
            }
        }
    }

    pub fn tutorial_window(&mut self, ctx: &egui::Context) {
        let Some(t) = self.tutorial else { return };
        let list = pages(t.track);
        let page = t.page.min(list.len() - 1);
        let last = page + 1 == list.len();

        // Keyboard: arrows turn pages, Enter advances, Esc closes.
        let (left, der, intro, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });

        let mut action: Option<u8> = None; // 0 previous, 1 next, 2 close, 3 beginner, 4 pro, 5 try it
        let mut jump: Option<usize> = None;
        #[allow(deprecated)]
        let id = egui::Id::new("tutorial");
        let frame = egui::Frame::new().fill(PANEL()).corner_radius(12.0).inner_margin(22.0).stroke(egui::Stroke::new(1.0, LINE()));
        let modal = egui::Modal::new(id).frame(frame).show(ctx, |ui| {
            ui.set_width(760.0);
            ui.horizontal(|ui| {
                for (p, name, a) in [(Track::Beginner, "Beginner tutorial", 3u8), (Track::Pro, "Pro tutorial", 4u8), (Track::Mcp, "AI (MCP) tutorial", 6u8)] {
                    let sel = t.track == p;
                    let txt = RichText::new(crate::i18n::t(name)).size(14.5).color(if sel { ACCENT() } else { MUTED() });
                    if ui.add(egui::Button::selectable(sel, txt)).clicked() {
                        action = Some(a);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(crate::i18n::t("Skip and go to editor")).clicked() {
                        action = Some(2);
                    }
                });
            });
            ui.add(egui::Separator::default().spacing(14.0));
            let track = crate::i18n::t(match t.track {
                Track::Beginner => "BEGINNERS",
                Track::Pro => "PROFESSIONALS",
                Track::Mcp => "AI ASSISTANTS",
            });
            ui.label(RichText::new(format!("{} · {} {} / {}", track, crate::i18n::t("STEP"), page + 1, list.len())).size(11.5).strong().color(ACCENT()));
            ui.add_space(4.0);
            ui.label(RichText::new(list[page].title).size(24.0).strong().color(TEXT()));
            ui.add_space(10.0);
            egui::ScrollArea::vertical().max_height(300.0).min_scrolled_height(300.0).show(ui, |ui| {
                ui.set_min_height(300.0);
                ui.label(RichText::new(list[page].text).size(15.0).color(TEXT()));
                if let Some((shown, copy)) = snippet(t.track, page, list[page].text) {
                    ui.add_space(8.0);
                    if let Some(code) = shown {
                        ui.add(egui::Label::new(RichText::new(code).monospace().size(13.0).color(TEXT())).selectable(true).wrap());
                        ui.add_space(6.0);
                    }
                    if ui.button(RichText::new(crate::i18n::t("Copy to clipboard")).color(ACCENT()).strong()).clicked() {
                        ui.ctx().copy_text(copy);
                        self.status = crate::i18n::t("Copied");
                    }
                }
            });
            ui.add_space(6.0);
            if go(t.track, page).is_some() && ui.button(RichText::new(crate::i18n::t("Try it")).color(ACCENT()).strong()).clicked() {
                action = Some(5);
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(page > 0, egui::Button::new(crate::i18n::t("Previous")).min_size(Vec2::new(96.0, 30.0))).clicked() {
                    action = Some(0);
                }
                let width = ui.available_width();
                let points = list.len() as f32 * 14.0;
                ui.add_space(((width - points - 170.0) / 2.0).max(0.0));
                for i in 0..list.len() {
                    let (r, dot) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::click());
                    ui.painter().circle_filled(r.center(), if dot.hovered() { 5.5 } else { 4.0 }, if i == page { ACCENT() } else if dot.hovered() { MUTED() } else { LINE() });
                    if dot.on_hover_text(list[i].title).clicked() {
                        jump = Some(i);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let text = crate::i18n::t(if last { "Open the editor" } else { "Next" });
                    let b = egui::Button::new(RichText::new(text).strong().color(Color32::WHITE)).fill(ACCENT()).min_size(Vec2::new(130.0, 30.0));
                    if ui.add(b).clicked() {
                        action = Some(1);
                    }
                });
            });
        });
        if modal.should_close() || esc {
            action = Some(2);
        }
        if der || intro {
            action = Some(1);
        }
        if left && page > 0 {
            action = Some(0);
        }
        if let (Some(i), Some(t)) = (jump, &mut self.tutorial) {
            t.page = i;
        }
        match action {
            Some(0) => {
                if let Some(t) = &mut self.tutorial {
                    t.page = t.page.saturating_sub(1);
                }
            }
            Some(1) => self.advance_tutorial(),
            Some(2) => self.close_tutorial(),
            Some(3) => self.open_tutorial(Track::Beginner),
            Some(4) => self.open_tutorial(Track::Pro),
            Some(6) => self.open_tutorial(Track::Mcp),
            Some(5) => {
                if let Some(to) = go(t.track, page) {
                    self.tutorial_try(to);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tracks_have_content() {
        assert_eq!(BEGINNER.len(), BEGINNER_ES.len(), "the Spanish beginner track must have the same pages");
        assert_eq!(PRO.len(), PRO_ES.len(), "the Spanish pro track must have the same pages");
        assert!(BEGINNER_ES.len() >= 3 && PRO_ES.len() >= 3);
        for p in BEGINNER_ES.iter().chain(PRO_ES) {
            assert!(!p.title.trim().is_empty() && !p.text.trim().is_empty());
        }
    }

    #[test]
    fn every_language_has_a_complete_tutorial() {
        for (code, json) in TUTORIALS {
            let t: TutorialJson = serde_json::from_str(json).unwrap_or_else(|e| panic!("{}.json is not valid: {}", code, e));
            assert_eq!(t.beginner.len(), BEGINNER_ES.len(), "{}: beginner pages", code);
            assert_eq!(t.pro.len(), PRO_ES.len(), "{}: pro pages", code);
            for p in t.beginner.iter().chain(&t.pro) {
                assert!(!p.title.trim().is_empty() && !p.text.trim().is_empty(), "{}: empty page", code);
            }
            assert!(OTHERS.contains_key(code), "{} was not loaded", code);
        }
        // Every interface language has its own tutorial (Spanish and English are in the code).
        for (code, _, _) in crate::i18n::LANGUAGES {
            assert!(matches!(*code, "es" | "en") || TUTORIALS.iter().any(|(c, _)| c == code), "{} has no tutorial", code);
        }
    }

    /// The template page (beginner page 3) must state the real number of templates.
    #[test]
    fn template_count_is_current() {
        let n = crate::model::TEMPLATES.len().to_string();
        let has_number = |t: &str| t.split(|c: char| !c.is_ascii_digit()).any(|w| w == n);
        assert!(has_number(BEGINNER[2].text), "English template page does not mention {}", n);
        assert!(has_number(BEGINNER_ES[2].text), "Spanish template page does not mention {}", n);
        for (code, json) in TUTORIALS {
            let t: TutorialJson = serde_json::from_str(json).unwrap();
            assert!(has_number(&t.beginner[2].text), "{}: template page does not mention {}", code, n);
        }
    }

    #[test]
    fn the_ai_track_has_something_to_copy_on_every_step() {
        assert_eq!(MCP.len(), MCP_ES.len());
        for list in [MCP, MCP_ES] {
            for (i, p) in list.iter().enumerate().skip(1) {
                let (_, copy) = snippet(Track::Mcp, i, p.text).unwrap_or_else(|| panic!("page {} has nothing to copy", i));
                assert!(!copy.is_empty());
            }
        }
        assert!(snippet(Track::Mcp, 1, "").unwrap().1.starts_with("claude mcp add lienzo-ui -- node "));
        let json: serde_json::Value = serde_json::from_str(&snippet(Track::Mcp, 2, "").unwrap().1).unwrap();
        assert!(json["mcpServers"]["lienzo-ui"]["args"][0].as_str().unwrap().ends_with("lienzo-ui-mcp.mjs"));
        for (code, json) in TUTORIALS {
            let t: TutorialJson = serde_json::from_str(json).unwrap();
            if !t.mcp.is_empty() {
                assert_eq!(t.mcp.len(), MCP.len(), "{}: MCP pages", code);
            }
        }
    }

    #[test]
    fn try_it_points_at_existing_pages() {
        for (track, len) in [(Track::Beginner, BEGINNER.len()), (Track::Pro, PRO.len())] {
            assert!((0..len).any(|i| go(track, i).is_some()));
            assert!((len..len + 20).all(|i| go(track, i).is_none()));
        }
    }

    #[test]
    fn old_spanish_tutorial_keys_still_load() {
        let old = r#"{ "novato": [ { "titulo": "A", "texto": "B" } ], "profesional": [ { "titulo": "C", "texto": "D" } ] }"#;
        let t: TutorialJson = serde_json::from_str(old).expect("a tutorial file with Spanish keys must load");
        assert_eq!((t.beginner[0].title.as_str(), t.beginner[0].text.as_str(), t.pro[0].title.as_str()), ("A", "B", "C"));
        let new = r#"{ "beginner": [ { "title": "A", "text": "B" } ], "pro": [ { "title": "C", "text": "D" } ] }"#;
        assert!(serde_json::from_str::<TutorialJson>(new).is_ok());
    }
}
