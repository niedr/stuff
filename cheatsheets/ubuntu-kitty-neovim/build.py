#!/usr/bin/env python3
"""Render the cheat sheet's Markdown subset to an A4 PDF with ReportLab."""

from pathlib import Path
import re
from xml.sax.saxutils import escape

from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.platypus import (
    Frame, PageBreak, PageTemplate, Paragraph, Preformatted, BaseDocTemplate,
    Spacer, Table, TableStyle,
)


HERE = Path(__file__).resolve().parent
FONT_DIR = Path('/usr/share/fonts/truetype/dejavu')
MARGIN = 31
TOP = 43
BOTTOM = 41
WIDTH = A4[0] - 2 * MARGIN
INK = colors.HexColor('#201F1F')
MUTED = colors.HexColor('#4D4D4D')
RULE = colors.HexColor('#B0B0B0')
SHADE = colors.HexColor('#ECECEC')
ROW_SHADE = colors.HexColor('#F7F7F7')
COMMAND_FONT = 'JetBrainsMono'
COMMAND_FILE = FONT_DIR.parent / 'jetbrains-mono' / 'JetBrainsMono-Regular.ttf'


def register_fonts():
    for name in ('DejaVuSans', 'DejaVuSans-Bold'):
        pdfmetrics.registerFont(TTFont(name, str(FONT_DIR / f'{name}.ttf')))
    pdfmetrics.registerFont(TTFont(COMMAND_FONT, str(COMMAND_FILE)))


def style(name, size, leading, *, font='DejaVuSans', color=INK, **options):
    return ParagraphStyle(name, fontName=font, fontSize=size, leading=leading,
                          textColor=color, **options)


TITLE = style('Title', 23, 27, font='DejaVuSans-Bold', spaceAfter=8,
              keepWithNext=True)
SECTION = style('Section', 12.5, 15, font='DejaVuSans-Bold', spaceBefore=9,
                spaceAfter=4, keepWithNext=True)
BODY = style('Body', 9.5, 12.5, spaceBefore=5, spaceAfter=3)
CELL = style('Cell', 9.5, 12)
TABLE_HEAD = style('TableHead', 9, 12, font='DejaVuSans-Bold')
CODE = style('Code', 10, 13, font=COMMAND_FONT, leftIndent=9)


def inline(text):
    """Preserve code spans, including literal punctuation such as <CR>."""
    return ''.join(f'<font name="{COMMAND_FONT}">{escape(part)}</font>'
                   if i % 2 else escape(part)
                   for i, part in enumerate(re.split(r'`([^`]+)`', text)))


def table_row(line):
    return [cell.strip().replace(r'\|', '|')
            for cell in re.split(r'(?<!\\)\|', line.strip()[1:-1])]


def make_table(lines, *, padding):
    header, separator, *body = map(table_row, lines)
    if len(header) != 2 or len(separator) != 2 or not all(
            re.fullmatch(r':?-{3,}:?', cell) for cell in separator):
        raise ValueError(f'Erwartet: Markdown-Tabelle mit zwei Spalten: {lines[0]}')
    if not body or any(len(row) != 2 for row in body):
        raise ValueError(f'Fehlerhafte Tabellenzeile (ein \u007c im Text als \\| schreiben): {lines[0]}')
    rows = [[Paragraph(inline(cell), TABLE_HEAD if i == 0 else CELL)
             for cell in row] for i, row in enumerate([header, *body])]
    result = Table(rows, colWidths=(WIDTH * .41, WIDTH * .59), repeatRows=1,
                   hAlign='LEFT', spaceAfter=1)
    result.setStyle(TableStyle([
        ('VALIGN', (0, 0), (-1, -1), 'TOP'),
        ('LEFTPADDING', (0, 0), (-1, -1), 6),
        ('RIGHTPADDING', (0, 0), (-1, -1), 8),
        ('TOPPADDING', (0, 0), (-1, -1), padding),
        ('BOTTOMPADDING', (0, 0), (-1, -1), padding),
        ('BACKGROUND', (0, 0), (-1, 0), SHADE),
        ('ROWBACKGROUNDS', (0, 1), (-1, -1), [colors.white, ROW_SHADE]),
        ('LINEBELOW', (0, 0), (-1, 0), .45, RULE),
    ]))
    return result


def story_from_markdown(markdown):
    lines = markdown.splitlines()
    story = []
    padding = 3.2
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith('# ') or not line.strip():
            i += 1
            continue
        if line.startswith('## ') or line.startswith('<!-- page: '):
            if story:
                story.append(PageBreak())
            title = line[3:] if line.startswith('## ') else line[11:-3].strip()
            if title.startswith('Ubuntu'):
                padding = 1.45
            elif line.startswith('<!-- page: '):
                padding = 1.8
            else:
                padding = 3.2
            story.append(Paragraph(inline(title), TITLE))
        elif line.startswith('### '):
            story.append(Paragraph(inline(line[4:]), SECTION))
        elif line.startswith('|'):
            start = i
            while i < len(lines) and lines[i].startswith('|'):
                i += 1
            story.append(make_table(lines[start:i], padding=padding))
            continue
        elif line.startswith('```'):
            end = i + 1
            while end < len(lines) and lines[end] != '```':
                end += 1
            if end == len(lines):
                raise ValueError('Nicht abgeschlossener Codeblock')
            story.extend([Spacer(1, 3), Preformatted('\n'.join(lines[i+1:end]), CODE)])
            i = end
        elif story:
            story.append(Paragraph(inline(line), BODY))
        i += 1
    return story


def page_chrome(canvas, doc):
    top = A4[1] - 29
    canvas.setFillColor(MUTED)
    canvas.setStrokeColor(RULE)
    canvas.setLineWidth(.45)
    canvas.setFont('DejaVuSans-Bold', 8)
    canvas.drawString(MARGIN, top, 'PERSÖNLICHES TASTENKÜRZEL-BLATT')
    canvas.setFont('DejaVuSans', 8)
    canvas.drawRightString(A4[0] - MARGIN, top, 'Ubuntu 22.04  /  Kitty  /  Neovim')
    canvas.line(MARGIN, top - 5, A4[0] - MARGIN, top - 5)
    canvas.line(MARGIN, 33, A4[0] - MARGIN, 33)
    canvas.drawString(MARGIN, 21, '+ = gleichzeitig   ·   → = nacheinander   ·   Super = Windows-Taste')
    canvas.drawRightString(A4[0] - MARGIN, 21, str(doc.page))


def main():
    register_fonts()
    document = BaseDocTemplate(str(HERE / 'cheatsheet.pdf'), pagesize=A4,
                               title='Ubuntu · Kitty · Neovim — Tastenkürzel')
    frame = Frame(MARGIN, BOTTOM, WIDTH, A4[1] - TOP - BOTTOM,
                  leftPadding=0, rightPadding=0, topPadding=0, bottomPadding=0)
    document.addPageTemplates(PageTemplate(id='A4', frames=[frame], onPage=page_chrome))
    document.build(story_from_markdown((HERE / 'cheatsheet.md').read_text(encoding='utf-8')))


if __name__ == '__main__':
    main()
