# Tutorial für Einsteiger

🌐 [English](TUTORIAL_BEGINNERS.md) · [Español](TUTORIAL_BEGINNERS.es.md) · [Português](TUTORIAL_BEGINNERS.pt.md) · [Français](TUTORIAL_BEGINNERS.fr.md) · [Deutsch](TUTORIAL_BEGINNERS.de.md) · [Italiano](TUTORIAL_BEGINNERS.it.md) · [Русский](TUTORIAL_BEGINNERS.ru.md) · [简体中文](TUTORIAL_BEGINNERS.zh.md) · [日本語](TUTORIAL_BEGINNERS.ja.md) · [한국어](TUTORIAL_BEGINNERS.ko.md)

Deine erste Oberfläche mit Lienzo UI und dein erster Export nach Unity. Du brauchst keine Programmierkenntnisse.

## 1. Installieren und öffnen

1. Lade `LienzoUI-windows.zip` von den GitHub-Releases oder von itch.io herunter.
2. Entpacke es und öffne `lienzo-ui.exe`.
3. Beim ersten Start öffnet sich das **Tutorial** (derselbe Inhalt, direkt in der App). Wenn du es beendest oder «Überspringen und zum Editor gehen» wählst, öffnet sich der Editor. Um es erneut zu sehen: die Schaltfläche **Tutorial** in der oberen Leiste oder **F1**.

Um die App auf Englisch zu verwenden: Schaltfläche **Barrierefreiheit** › **Sprache** › English.

![Tutorial in der App](images/tutorial.png)

## 2. Der Bildschirm

| Bereich | Was dort ist |
|---|---|
| Obere Leiste | Datei, Bearbeiten, Ansicht, Arbeitsfläche, **Testen**, Name des Entwurfs, **Barrierefreiheit**, **Prüfen**, **Themes**, **Tutorial**, **Speichern**, **Code…**, **In Unity exportieren** |
| Linke Leiste | **Hierarchie** (Ebenen), **Elemente**, **Vorlagen**, **Text**, **Bilder**, **Plugins**, **Community** |
| Mitte | Die Arbeitsfläche: der Bildschirm deines Spiels (standardmäßig 1920 × 1080) |
| Rechts | Der **Inspektor**: Eigenschaften der Auswahl |

![Editor](images/editor.png)

## 3. Mit einer Vorlage beginnen

Unter **Vorlagen** wählst du eines von 15 Layouts: Hauptmenü, Spiel-HUD, Dialogfenster, Einstellungen, Inventar, Pausenmenü, Spielende, Levelauswahl, Ladebildschirm, Charakterdialog, Rangliste oder Charakterauswahl. Alles darin kannst du ändern, und Strg+Z macht die Änderung rückgängig. Um von vorne zu beginnen: «Leer». Zwei davon sind im Pixel-Art-Stil: Pixel-RPG-HUD und Pixel-Hauptmenü.

## 4. Bearbeiten

- Ziehe Elemente aus **Elemente** auf die Arbeitsfläche. **Fertige Komponenten** enthält Buttons, Lebens- und Manabalken, Karten, Abzeichen und Inventarfelder.
- **Text** enthält Überschriftenstile und HUD-Teile: Punkte, Timer, Münzen, Schadenszahlen, Combo, Levelmarkierung und Untertitel.
- Klick wählt aus; Ziehen verschiebt; die Ecken ändern die Größe; der obere Griff dreht.
- Doppelklick auf einen Text, um ihn zu schreiben.
- Im **Inspektor** änderst du Farben, Rahmen, Schatten, Schriften und Anker.

| Tastenkürzel | Aktion |
|---|---|
| Strg+Z / Strg+Y | Rückgängig / Wiederholen |
| Strg+D / Entf | Duplizieren / Löschen |
| Strg+G / Strg+Umschalt+G | Gruppieren / Gruppierung aufheben |
| Pfeile (Umschalt) | 1 px verschieben (10 px) |
| Strg+S | Speichern |
| F5 | Testen |
| Strg+E | In Unity exportieren |
| F1 | Tutorial |

## 5. Testen

Drücke **Testen** (F5): Die Oberfläche wird interaktiv, und du kannst andere Bildschirme wählen (Handy, 4:3, Ultrawide 21:9), um zu sehen, wie sie sich anpasst. Esc verlässt den Testmodus, und der Entwurf kehrt in den Zustand vor dem Test zurück.

## 6. Prüfen

Drücke **Prüfen** in der oberen Leiste. Es warnt vor zu kleiner Schrift, schwachem Kontrast, Buttons, die zum Antippen zu klein sind, Elementen außerhalb der Seite, doppelten Namen und fehlenden Bildern. Klicke auf eine Warnung, um dieses Element auszuwählen und zu korrigieren.

## 7. In Unity exportieren

1. Drücke **In Unity exportieren** (Strg+E). Beim ersten Mal wähle deinen Projektordner (den, der `Assets` enthält).
2. Geh zurück zu Unity: Der Entwurf erscheint als Prefab in `Assets/EditorGUI/Prefabs`.
3. Zieh es in die Szene, oder nutze das Menü **Tools › Lienzo UI › Import design into scene…**.

Bei jedem erneuten Export aktualisiert Unity das Prefab von selbst.

### Nach Unreal Engine oder Godot exportieren

Dieselbe Schaltfläche Exportieren (Ctrl+E) funktioniert mit Unreal Engine und Godot: Wählen Sie den Projektordner, und Lienzo UI erkennt die Engine.

• Unreal Engine 5.8: Wählen Sie den Ordner mit der Datei .uproject. Lienzo UI schreibt das Design nach LienzoUI/ und installiert das kostenlose UI Canvas-Plugin. Wenn der Unreal-Editor geöffnet wird, erstellt er ein Widget Blueprint (WBP_…) in /Game/UICanvas/Widgets.
• Godot 4: Wählen Sie den Ordner mit project.godot. Lienzo UI schreibt eine Szene aus Control-Nodes und das zugehörige GDScript nach res://lienzo_ui/. Öffnen Sie die Datei .tscn oder instanziieren Sie sie in Ihrem Spiel.
• Code… zeigt die Godot-Szene und das Skript vor dem Exportieren an.

Anleitungen: docs/UNREAL.md und docs/GODOT.md.

## Mitgelieferte Bilder

Der Tab Bilder in der linken Leiste enthält fertige Grafiken, ganz ohne eigene Dateien:

- Die Chips oben filtern nach Deine Bilder, Hintergründe, Rahmen, Buttons, Symbole, Pixel-Art und Farbverläufe. Die Suche findet nach Name oder Tag.
- Klicke auf einen Eintrag, um ihn hinzuzufügen, oder ziehe ihn auf die Arbeitsfläche. Rahmen und Buttons haben schon ihren 9-Slice-Rand und lassen sich dehnen, ohne dass die Ecken verzerrt werden. Hintergründe landen hinter allem anderen.
- Das Bild wird beim ersten Benutzen in deine Bibliothek kopiert und zusammen mit dem Entwurf nach Unity exportiert.
- Bei Pixel-Art-Sprites aktivierst du „Pixel-Art“ im Inspektor der Arbeitsfläche (nichts ausgewählt), damit sie scharf bleiben.

## Hochformat-Bildschirme

Smartphones hält man oft hochkant. Lienzo UI führt dafür ein zweites Layout, ohne das erste anzutasten:

- Wechsle die Ansicht mit den Schaltflächen Landschaft / Porträt in der oberen Leiste.
- Öffne bei nichts Ausgewähltem im Inspektor „Hochformat-Layout“ und klicke auf „Hochformat-Layout erstellen“. Die Elemente starten dort, wo sie im Querformat sind.
- In der Hochformat-Ansicht ändert alles, was du verschiebst oder skalierst, nur das Hochformat-Layout. Rechtsklick auf ein Element › „Auf Querformat zurücksetzen“ macht eine Änderung rückgängig.
- Der Export enthält beide Layouts: In Unity wechselt das Prefab von selbst zum Hochformat, wenn der Bildschirm höher als breit ist.

Jede Vorlage bringt bereits ein eigenes Hochformat-Layout mit: Wende eine Vorlage an und drücke Porträt, um sie für Smartphones ausgelegt zu sehen (1080 × 1920).

## Aus Unity importieren

Du hast schon eine Oberfläche in Unity? Hole sie in Lienzo UI:

- Datei › Aus Unity importieren…
- Wähle ein uGUI-Prefab (.prefab) oder einen Entwurf, den Lienzo UI früher exportiert hat (Assets/EditorGUI/Designs/….json).
- Er öffnet sich als neuer, ungespeicherter Entwurf: Speichere ihn als Projekt, um ihn zu behalten.
- Konnte etwas nicht exakt umgesetzt werden, listet ein Fenster die Warnungen auf, damit nichts stillschweigend verloren geht.
- Findet Lienzo UI deinen Unity-Projektordner, werden die Bilder des Entwurfs automatisch gefunden.

## Verliere deine Arbeit nicht

- Automatisch speichern: Etwa jede Minute legt Lienzo UI eine Wiederherstellungskopie an. Du kannst das unter Barrierefreiheit › Automatisch speichern ausschalten.
- Wird die App unerwartet beendet, fragt sie beim nächsten Start „Nicht gespeicherte Arbeit wiederherstellen…?“. Mit Wiederherstellen holst du sie zurück, mit Verwerfen löschst du sie. Wiederhergestellte Arbeit ist noch keine gespeicherte Datei: Drücke Strg+S, um sie zu behalten.
- Strg+S speichert dein Projekt weiterhin wie gewohnt.
- Rückgängig (Strg+Z) merkt sich bis zu 200 Schritte (und hat eine Speichergrenze). Werden die ältesten verworfen, zeigt die Statusleiste „Verlauf gekürzt“.

## Community

Der Tab Community in der linken Leiste ist ein gemeinsamer Katalog mit Plugins, Bildern, Schriften, Vorlagen, Elementen und Themes:

- Stöbern und Installieren geht ohne Konto: suchen und auf Installieren klicken.
- Zum Hochladen, Melden oder Herzen-Vergeben meldest du dich mit GitHub oder Google an und wählst einen öffentlichen Namen. Keine Passwörter: Die App speichert nur diesen Namen.
- Beim Anlegen deines Profils akzeptierst du die Regeln: keine Malware, kein Hass, kein Plagiat und keine nicht gekennzeichneten Inhalte ab 18. Den vollständigen Text findest du in docs/TERMS.md und docs/COMMUNITY_GUIDELINES.md.
- Inhalte ab 18 sind ausgeblendet, außer du meldest dich an und aktivierst „Inhalte ab 18 anzeigen“.
- Alles Geteilte wird vor der Veröffentlichung geprüft, und du kannst melden, was gegen die Regeln verstößt.

Drücke bei Schriften und Plugins auf Vorschau, um einen Beispieltext zu sehen oder vor der Installation zu lesen, was ein Plugin macht und wie sein Code aussieht; es wird nichts installiert. Drücke auf Übersetzen, um jede Beschreibung in deiner Sprache zu lesen. Dabei wird ein kostenloser Online-Dienst genutzt, nur wenn du darauf drückst, und „Original anzeigen“ führt zurück.

## Nächste Schritte

- [Tutorial für Profis](TUTORIAL_PROS.de.md): was der Export erzeugt und wo du deine Logik ablegst.
- [MCP-Server](MCP.md): bitte eine KI in natürlicher Sprache um Änderungen.

<!-- lienzo-ui:whats-new -->

## Nach Roblox und Fortnite exportieren

Drücke Exportieren (Ctrl+E) und wähle den Projektordner: Die Engine wird erkannt.

- Roblox (ein Rojo-Projekt oder ein Ordner mit einer Place-Datei): Du erhältst eine .rbxmx-ScreenGui zum Einfügen in StarterGui, dein eigenes View-Skript und die Bilder. Lade die Bilder hoch und trage ihre IDs in images.luau ein. Auf hohen Bildschirmen wird das Hochformat-Layout angewendet.
- Aktiviere für Übersetzungen in den Einstellungen der Arbeitsfläche „Text an sein Feld anpassen (Roblox)“: Längere Texte werden verkleinert, damit sie hineinpassen.
- Fortnite (UEFN), experimentell: Verse-UI-Code, der noch nicht in UEFN kompiliert wurde.

Anleitungen: docs/ROBLOX.md und docs/FORTNITE.md.

## RPG Maker MV, Visual Novel Maker, RPG in a Box

- RPG Maker MV: Aktiviere das Plugin LienzoUI im Plugin Manager und verwende den Plugin-Befehl „LienzoUI open Name“ (Menü) oder „LienzoUI hud Name“. Die Ereignisdatei verbindet Steuerelemente mit Switches, Variablen und Common Events.
- Visual Novel Maker: Schließe das Projekt vor dem Exportieren; bearbeite danach ein beliebiges Skript und speichere, damit der Editor das Spiel neu erstellt. Zeige es über einen Script-Befehl mit LienzoUI.open("Name") an.
- RPG in a Box: Der Entwurf wird zu einem Widget; zeige es mit show_widget("name") an. Die Schaltflächen verwenden das Theme deines Spiels.

Bewahre eine Sicherungskopie deines Projekts auf. Anleitungen: docs/RPGMAKER.md, docs/VNMAKER.md und docs/RPGINABOX.md.

## Photopea, PhotoCraft und ForgeGUI

- PSD-Export: „Bild…“ öffnen und PSD wählen. Jedes Element wird eine Ebene und die Hierarchie wird zu Gruppen; Texte werden als Pixel gespeichert.
- PSD-Import: Datei › PSD importieren…. Jede Ebene wird ein Bildelement, Gruppen bleiben erhalten.
- Grafikpakete: Unter Bilder holen „Paket importieren (ZIP)…“ oder „Ordner importieren…“ alles hinein, was ein ForgeGUI-Export (oder ein beliebiges Symbolpaket) enthält.

Anleitungen: docs/PSD_AND_TOOLS.md und docs/FORGEGUI.md.

## Bearbeitungswerkzeuge

- Stil kopieren / Stil einfügen: Ctrl+Alt+C und Ctrl+Alt+V.
- Pipette: Drücke I und klicke auf eine Farbe; mit Shift wird sie auf den Rahmen angewendet.
- Verlauf: Ctrl+H listet deine Schritte auf; klicke einen an, um dorthin zu springen.
- Bild anpassen…: Helligkeit, Kontrast, Sättigung, Farbton, Spiegeln, Drehen und Zuschneiden. Dein Originalbild bleibt in der Bibliothek erhalten.
- Bild… (Ctrl+Alt+E): Speichere den Entwurf als PNG, JPEG, WebP, BMP, PDF oder PSD.

## Mit KI-Assistenten arbeiten

Lienzo UI enthält einen MCP-Server (im Ordner mcp) für Claude, Cursor, VS Code und andere Assistenten. Sie können Entwürfe aus Vorlagen erstellen, Elemente bearbeiten, sie prüfen, Screenshots machen und in jede Engine exportieren.

- Zusätzliche Werkzeuge importieren Bildpakete und PSD-Dateien, speichern PSD-Dateien und schreiben Roblox-Bild-IDs.
- Exporte schreiben direkt in das Projekt: Fordere zuerst einen Probelauf (Dry-Run) an und lies die Liste.

Anleitung: docs/MCP.md.

## Dein KI-Assistent, direkt in Lienzo UI

Lienzo UI enthält einen MCP-Server: ein kleines Programm, mit dem ein Assistent wie Claude, Cursor, VS Code oder Windsurf gemeinsam mit dir an deinen Entwürfen arbeiten kann.

Er kann Entwürfe aus Vorlagen erstellen, Elemente ändern, sie prüfen, Screenshots machen und in jede Engine exportieren.

Du brauchst nur Node.js 18 oder neuer. Die nächsten Seiten verbinden ihn Schritt für Schritt; jede hat eine Schaltfläche, um das Benötigte zu kopieren.

## Schritt 1: Claude Code verbinden

Öffne ein Terminal, füge den Befehl unten ein und drücke Enter. Damit wird der Server unter dem Namen „lienzo-ui“ registriert.

Starte dann Claude Code und gib /mcp ein, um zu prüfen, ob er verbunden ist.

```powershell
claude mcp add lienzo-ui -- node "PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"
```

## Schritt 2: oder eine andere App verbinden

Claude Desktop, Cursor und Windsurf verwenden eine JSON-Einstellungsdatei (claude_desktop_config.json, .cursor/mcp.json…). Füge den Block unten hinzu, speichere und starte die App neu.

VS Code verwendet .vscode/mcp.json mit „servers“ statt „mcpServers“ und "type": "stdio".

```json
{ "mcpServers": { "lienzo-ui": { "command": "node", "args": ["PATH/TO/lienzo-ui/mcp/lienzo-ui-mcp.mjs"] } } }
```

## Schritt 3: dein erster Entwurf

Kopiere diese Anfrage und füge sie in den Chat deines Assistenten ein:

> Rufe lienzo_info auf und erstelle dann einen Entwurf namens Shop aus einer Vorlage, mit einem Titel, drei Artikelkarten und einem Kaufen-Button. Zeig mir einen Screenshot.

Entwürfe werden im Ordner designs des Servers gespeichert; öffne sie in Lienzo UI über Datei › Öffnen.

## Schritt 4: verfeinern und prüfen

Bitte in deinen eigenen Worten um Änderungen. Zum Beispiel:

> Mach den Kaufen-Button größer und grün, führe dann review_design für Shop aus und behebe jedes gemeldete Problem.

Die Prüfung kontrolliert kleine Schrift, geringen Kontrast, zu kleine Tippflächen, Elemente außerhalb der Seite und fehlende Bilder.

## Schritt 5: sicher exportieren

Beim Exportieren wird direkt in dein Spielprojekt geschrieben: Die einzige Bestätigung ist die, nach der dein Assistent fragt. Beginne immer mit einem Probelauf (Dry-Run):

> Exportiere Shop mit dry_run true in mein Projekt unter C:\Spiele\MeinSpiel, zeig mir die Dateiliste und warte auf mein OK, bevor du exportierst.

Nutze Versionskontrolle für dein Projekt, damit sich jeder Export rückgängig machen lässt.

## Schritt 6: Grafik, PSD und Roblox

Der Server holt auch Grafiken und Dateien herein:

> Importiere die Bilder aus C:\Downloads\icons.zip und verwende das Münzsymbol in Shop.

> Erstelle einen Entwurf aus C:\Grafik\menu.psd.

> Speichere Shop als PSD.

> Trage diese Roblox-Asset-IDs in den exportierten Entwurf Shop ein und exportiere erneut.

Alle Werkzeuge und ihre Parameter stehen in docs/MCP.md.
