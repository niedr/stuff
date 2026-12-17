# Ubuntu · Kitty · Neovim

`+` = gleichzeitig drücken · `→` zwischen Tastenfolgen = nacheinander drücken · `Super` = Windows-Taste.

## Ubuntu · GNOME 42

### Dock und App-Start

| Kürzel | Aktion |
|---|---|
| `Super+Q` | Dock und seine aktuellen Nummern kurz anzeigen |
| `Super+Shift+Zahl` | Neues Dock-App-Fenster, falls unterstützt (`0` = Platz 10) |
| `Super+Shift+C / H` | Chrome als Standardbrowser / persönlichen Ordner öffnen |
| `Super+Shift+R / T / S` | Taschenrechner / Thunderbird / Systemeinstellungen öffnen |

### Fenster wechseln und anordnen

| Kürzel | Aktion |
|---|---|
| `Alt+Tab` / `Super+Tab` | Zwischen Fenstern / Apps wechseln |
| `Alt+^` oder `Super+^` | Fenster derselben App wechseln (`^`: Taste über Tab) |
| `Alt+Esc` / `Alt+F6` | Fenster / Fenster derselben App direkt durchgehen |
| `Shift` zusätzlich | Bei den Wechselkürzeln oben rückwärts durchgehen |
| `Super+← / →` | Links / rechts andocken |
| `Super+↑ / ↓` | Maximieren / wiederherstellen bzw. abdocken |
| `Alt+F10` / `Alt+F5` | Maximierung umschalten / aufheben |
| `Super+H` / `Alt+F4` | Fenster minimieren / schließen |
| `Super+D` / `Strg+Alt+D` / `Strg+Super+D` | Desktop anzeigen / Fenster zurückholen |
| `Alt+Leertaste` | Fenstermenü öffnen |
| `Alt+F7 / F8` | Fenster per Tastatur verschieben / Größe ändern |
| `Super+Shift+Pfeil` | Fenster auf den Monitor in Pfeilrichtung verschieben |
| `Super` + linke / mittlere Maustaste ziehen | Fenster verschieben / Größe ändern |

### Arbeitsflächen

| Kürzel | Aktion |
|---|---|
| `Super+Bild↑ / Bild↓` | Arbeitsfläche zurück / vor |
| `Super+Alt+← / →` oder `Strg+Alt+← / →` | Ebenfalls Arbeitsfläche zurück / vor |
| `Super+Pos1 / Ende` | Erste / letzte Arbeitsfläche |

`Shift` nimmt bei allen drei Kürzeln das Fenster mit. Arbeitsflächen: dynamisch, nur Hauptmonitor; `Strg+Alt+↑ / ↓` (auch mit `Shift`) wäre für ein vertikales Layout.

### Screenshots, Bildschirmaufnahme und System

| Kürzel | Aktion |
|---|---|
| `Druck` | Menü: Bereich, Fenster, ganzer Bildschirm, Aufnahme |
| `Shift+Druck` / `Alt+Druck` | Ganzen Bildschirm / aktives Fenster direkt fotografieren |
| `Strg+Shift+Alt+R` | Bedienoberfläche zur Bildschirmaufnahme öffnen |
| `Super+L` / `Strg+Alt+Entf` | Bildschirm sperren / Abmeldedialog öffnen |
| `Super+V` oder `Super+M` / `Super+N` | Kalender und Meldungen öffnen / aktive Meldung fokussieren |
| `Super+P` / `Super+O` | Anzeigemodus wechseln / Drehsperre (geräteabhängig) |
| `Super+Leertaste` | Tastaturlayout wechseln (`Shift` rückwärts; nur Deutsch) |
| `Super+F10` | Anwendungsmenü öffnen, sofern vorhanden |
| `Strg+Alt+Tab` / `Strg+Alt+Esc` | GNOME-Bereich: Auswahl / direkt; `Shift` rückwärts |
| `Super+Alt+↑ / ↓` | In der Übersicht zwischen Fenster- und App-Ansicht wechseln |
| `Super+Alt+S` / `Super+Alt+8` | Bildschirmleser / Bildschirmlupe umschalten |
| `Super+Alt+= / −` | Bei aktiver Lupe hinein- / herauszoomen |
| Sondertasten, falls vorhanden | Lautstärke, Stumm, Mikrofon, Helligkeit, Tastaturlicht, Medien, Funk, Bluetooth, Touchpad, Ruhezustand, Auswerfen |
| `Shift` / `Alt` + Lautstärketasten | Feinere Schritte / Änderung ohne Rückmeldeton |

## Kitty · Terminal

### Panes (Terminalbereiche in einem Tab)

| Kürzel | Aktion |
|---|---|
| `Strg+Shift+D` → `h / j / k / l` | Aktives Pane splitten: neues Pane links / unten / oben / rechts |
| `Strg+Shift+Enter` / `Strg+Shift+W` | Neues Pane öffnen / aktives Pane schließen |
| `Strg+Shift+1…9, 0` | Pane 1–10 direkt fokussieren |
| `Strg+Shift+F7` → Markierung | Sichtbares Pane fokussieren, ohne es zu verschieben |
| `Strg+Shift+[` / `Strg+Shift+]` | Vorheriges / nächstes Pane fokussieren |
| `Strg+Shift+F8` → Markierung | Aktives Pane mit dem gewählten Pane tauschen |
| `Strg+Shift+F / B` | Pane in der Reihenfolge vor / zurück verschieben |
| `Strg+Shift+R` / `Strg+Shift+L` | Größenmodus starten / nächstes Layout wählen |

Die Richtungs-Splits schalten den aktiven Tab bei Bedarf ins Splits-Layout. `[`, `]` sind die Zeichen der hinterlegten Tasten; auf einer deutschen Tastatur ist der Fokuswechsel über `Strg+Shift+F7` oder die Nummern oft bequemer.

### Tabs und Desktop-Fenster

| Kürzel | Aktion |
|---|---|
| `Strg+Shift+T / Q` | Tab öffnen / aktiven Tab schließen |
| `Strg+Tab` / `Strg+Shift+Tab` | Nächster / vorheriger Tab |
| `Strg+Shift+→ / ←` | Ebenfalls nächster / vorheriger Tab |
| `Strg+Shift+. / ,` | Aktiven Tab nach rechts / links verschieben |
| `Strg+Shift+Alt+T` | Tab umbenennen |
| `Strg+Shift+N` | Eigenes Kitty-Desktop-Fenster öffnen |

### Terminalverlauf

| Kürzel | Aktion |
|---|---|
| `Strg+Shift+/` | Im Terminalverlauf suchen; eine Textauswahl wird übernommen |
| `Strg+Shift+H` | Verlauf in `less` öffnen: `/` sucht, `n` springt weiter, `q` schließt |
| `Strg+Shift+Bild↑ / Bild↓` | Eine Seite hoch / runter scrollen |
| `Strg+Shift+↑ / ↓` (auch `K / J`) | Eine Zeile hoch / runter scrollen |

### Unicode und Hintergrund

| Kürzel | Aktion |
|---|---|
| `Strg+Shift+U` | Unicode-Zeichen suchen und eingeben |
| `Strg+Shift+A` → `M / L` | Hintergrund deckender / durchsichtiger |
| `Strg+Shift+A` → `1 / D` | Ganz deckend / zurück auf deinen Standardwert (85 %) |

## Neovim · Fenster, Dateien und Editor

### Deine Belegung und Ex-Befehle

| Kürzel / Befehl | Aktion |
|---|---|
| `Leertaste` → `w / q / h` | Speichern / Fenster schließen / Suchmarkierung ausblenden |
| `:e datei` / `:e .` | Datei öffnen (`Tab` ergänzt Pfade) / Ordner im Dateibrowser öffnen |
| `:w datei` | Unter dem angegebenen Pfad schreiben |
| `:q` / `:qa` | Fenster schließen / Neovim beenden, wenn keine ungespeicherten Änderungen im Weg sind |
| `:e!` | Datei neu laden und ungespeicherte Änderungen verwerfen |
| `:pwd` | Arbeitsverzeichnis anzeigen |
| `:sp [datei]` / `:vs [datei]` | Split oben/unten / links/rechts (`:split` / `:vsplit`); ohne Pfad dieselbe Datei |
| `Strg+W` → `h / j / k / l` | Fokus im Split links / runter / hoch / rechts |
| `Strg+W` → `=` / `:only` | Splits gleich groß machen / nur aktiven Split offen lassen |
| `:ls` / `:b 3` oder `:b name` | Buffer auflisten / nach Nummer oder Name wechseln |
| `:bn` / `:bp` / `Strg+^` | Nächster / vorheriger / zuletzt benutzter Buffer |
| `:bd` | Buffer schließen, Datei nicht von der Platte löschen |
| `:tabnew [datei]` / `:tabclose` | Tab öffnen / schließen |
| `gt` / `gT` | Nächster / vorheriger Tab |

Buffer = Datei oder Text im Speicher. Split = Ansicht darauf. Tab = Gruppe von Ansichten.

### Suchen, Ersetzen und Extras

| Kürzel / Befehl | Aktion |
|---|---|
| `/text` / `n` / `N` | Suchen / in Suchrichtung / in Gegenrichtung weiterspringen |
| `*` / `#` | Wort unter dem Cursor vorwärts / rückwärts suchen |
| `:%s/alt/neu/gc` | In der ganzen Datei ersetzen und jeden Treffer bestätigen |
| `:s/alt/neu/g` | Alle Treffer auf der aktuellen Zeile ersetzen |
| `:42` oder `42G` | Zu Zeile 42 springen |
| `:copen` / `:cn` / `:cp` | Quickfix-Trefferliste öffnen / nächster / vorheriger Treffer |
| `:term` | Terminal öffnen; `Strg+\` → `Strg+N` zurück in den Normalmodus |
| `:set wrap!` / `:set relativenumber!` | Visuellen Umbruch / relative Zeilennummern umschalten |
| `:help thema` | Eingebaute Hilfe öffnen, z. B. `:help windows` |

<!-- page: Neovim · Editieren und Keymaps -->

### Bewegen und editieren (Normalmodus)

| Kürzel | Aktion |
|---|---|
| `w / b / e` | Nächster / vorheriger Wortanfang / Wortende |
| `0 / ^ / $` | Zeilenanfang / erstes Nicht-Leerzeichen / Zeilenende |
| `gg / G` | Dateianfang / Dateiende |
| `f → Zeichen` / `t → Zeichen` | Auf / vor Zeichen in der Zeile; `F / T` suchen nach links |
| `; / ,` | Letzten `f`-/`t`-Sprung wiederholen / Gegenrichtung |
| `%` / `zz` | Zur Gegenklammer / Zeile im Bildschirm zentrieren |
| `Strg+D / Strg+U` | Halbe Bildschirmseite runter / hoch |
| `Strg+O / Strg+I` | Sprungliste zurück / vor |
| `a / A` | Nach dem Cursor / am Zeilenende schreiben |
| `x` / `r → Zeichen` | Zeichen löschen / ersetzen |
| `dd / yy` | Ganze Zeile ausschneiden / kopieren; z. B. `3dd` für drei Zeilen |
| `u / Strg+R` / `.` | Rückgängig / wiederherstellen / letzte Änderung wiederholen |
| `>> / <<` / `J` | Zeile einrücken / ausrücken / nächste Zeile anhängen |

### Textobjekte, Auswahl und Makros

| Kürzel | Aktion |
|---|---|
| `dw` | Vom Cursor bis zum nächsten Wortanfang löschen |
| `diw / ciw / yiw` | Wort löschen / ändern / kopieren, auch mitten im Wort |
| `ci" / da"` | Text in `"…"` ändern / samt Anführungszeichen löschen |
| `ci( / da(` | Klammerinhalt ändern / samt Klammern löschen |
| `vip` | Absatz visuell auswählen |
| `v / V / Strg+V` | Zeichen / Zeilen / Block auswählen; dann z. B. `y`, `d`, `>` |
| `gv` | Letzte visuelle Auswahl wiederherstellen |
| `"+y / "+p` | System-Zwischenablage nutzen (bei dir Standard) |
| `qa` → Aktionen → `q` | Makro in Register `a` aufnehmen und Aufnahme beenden |
| `@a / @@` | Makro `a` ausführen / zuletzt ausgeführtes Makro wiederholen |

Textobjekte kombinieren: `d` = löschen, `c` = ändern, `y` = kopieren. `i` = innen; `a` nimmt je nach Objekt die Begrenzung oder angrenzende Leerzeichen mit.

### Eigene Keymap in `~/.config/nvim/init.lua`

```lua
vim.keymap.set("n", "<leader>v", "<cmd>vsplit<CR>", {
  desc = "Split links/rechts öffnen",
})
```

`"n"` = Normalmodus (`"i"` Insert, `"x"` Visual). `<leader>v` = Leertaste → v. `<cmd>vsplit<CR>` = `:vsplit` ausführen; `desc` ist die Beschreibung. Zum Prüfen, ob die Folge bereits belegt ist: `:nmap <Space>v`. Nach dem Eintragen Neovim neu starten.

| Schreibweise | Beispiel |
|---|---|
| `C-` (Strg), `S-` (Shift), `A-` oder `M-` (Alt) | `<C-v>`, `<S-Tab>`, `<A-v>` |
| `D-` (Super), `<Tab>`, `<Space>`, `<CR>`, `<Esc>` | `<D-v>` = Super+v, sofern Ubuntu und Kitty es weitergeben |
| Modifikatoren kombinieren | `<C-S-Tab>` = Strg+Shift+Tab. `<C-V>` und `<C-v>` sind beide Strg+v; mit Shift: `<C-S-v>`. |

Vorsicht bei belegten Tasten: `Strg+Shift+V` fügt in Kitty ein, `Super+Q` zeigt in Ubuntu die Dock-Nummern. Beides erreicht Neovim dann nicht als Tastenkürzel.
