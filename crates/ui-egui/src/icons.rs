//! WordCraft's icon set: SVG documents on a 20×20 view box, registered as the app icon set beside
//! the framework's catalog, plus the Insert › Icons library glyph.

use std::borrow::Cow;

use craft::behavior::IconId;
mod glyphs;

use craft::ui::primitives::{AppIcons, Glyph, IconSpec, register_app_icons};
use craft::ui::style::UiTokens;
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

/// One row per file in `crates/ui-egui/icons/`, in sorted order: the icon's name and its document.
///
/// The names come from the exporter's file names, so a reader names an icon exactly as its file does.
static WORDCRAFT_ICONS_TABLE: &[(&str, &[u8])] = &[
    ("accept", include_bytes!("../icons/lucide/check-check.svg")),
    ("accessibility", include_bytes!("../icons/lucide/accessibility.svg")),
    ("addNote", include_bytes!("../icons/addNote.svg")),
    ("addPen", include_bytes!("../icons/addPen.svg")),
    ("addShape", include_bytes!("../icons/addShape.svg")),
    ("addText", include_bytes!("../icons/lucide/text-cursor-input.svg")),
    ("addins", include_bytes!("../icons/addins.svg")),
    ("addressBlock", include_bytes!("../icons/addressBlock.svg")),
    ("align", include_bytes!("../icons/lucide/align-horizontal-justify-center.svg")),
    ("alignCenter", include_bytes!("../icons/lucide/align-center.svg")),
    ("alignLeft", include_bytes!("../icons/lucide/align-left.svg")),
    ("alignRight", include_bytes!("../icons/lucide/align-right.svg")),
    ("alignText", include_bytes!("../icons/alignText.svg")),
    ("altText", include_bytes!("../icons/altText.svg")),
    ("arrangeAll", include_bytes!("../icons/lucide/layout-grid.svg")),
    ("autofit", include_bytes!("../icons/autofit.svg")),
    ("bibliography", include_bytes!("../icons/lucide/library.svg")),
    ("blankPage", include_bytes!("../icons/lucide/file.svg")),
    ("blockAuthors", include_bytes!("../icons/lucide/user-lock.svg")),
    ("bold", include_bytes!("../icons/lucide/bold.svg")),
    ("wordcraft.bookmark", include_bytes!("../icons/lucide/bookmark.svg")),
    ("borderPainter", include_bytes!("../icons/borderPainter.svg")),
    ("borders", include_bytes!("../icons/lucide/grid-2x2.svg")),
    ("breaks", include_bytes!("../icons/lucide/separator-horizontal.svg")),
    ("bringForward", include_bytes!("../icons/lucide/bring-to-front.svg")),
    ("bullets", include_bytes!("../icons/lucide/list.svg")),
    ("canvas", include_bytes!("../icons/lucide/frame.svg")),
    ("caption", include_bytes!("../icons/lucide/captions.svg")),
    ("case", include_bytes!("../icons/lucide/case-sensitive.svg")),
    ("ccCheckBox", include_bytes!("../icons/ccCheckBox.svg")),
    ("ccComboBox", include_bytes!("../icons/ccComboBox.svg")),
    ("ccDate", include_bytes!("../icons/ccDate.svg")),
    ("ccDropDown", include_bytes!("../icons/ccDropDown.svg")),
    ("ccGallery", include_bytes!("../icons/ccGallery.svg")),
    ("ccPicture", include_bytes!("../icons/ccPicture.svg")),
    ("ccPlainText", include_bytes!("../icons/ccPlainText.svg")),
    ("ccRepeat", include_bytes!("../icons/ccRepeat.svg")),
    ("ccRichText", include_bytes!("../icons/lucide/text-select.svg")),
    ("cellAlign", include_bytes!("../icons/cellAlign.svg")),
    ("cellMargins", include_bytes!("../icons/cellMargins.svg")),
    ("changeChartType", include_bytes!("../icons/changeChartType.svg")),
    ("charborder", include_bytes!("../icons/charborder.svg")),
    ("chart", include_bytes!("../icons/lucide/chart-column.svg")),
    ("chartData", include_bytes!("../icons/chartData.svg")),
    ("chartTitle", include_bytes!("../icons/chartTitle.svg")),
    ("wordcraft.check", include_bytes!("../icons/check.svg")),
    ("checkErrors", include_bytes!("../icons/checkErrors.svg")),
    ("chevronDoubleRight", include_bytes!("../icons/chevronDoubleRight.svg")),
    ("chevronDown", include_bytes!("../icons/chevronDown.svg")),
    ("chevronLeft", include_bytes!("../icons/chevronLeft.svg")),
    ("chevronRight", include_bytes!("../icons/chevronRight.svg")),
    ("chevronUp", include_bytes!("../icons/chevronUp.svg")),
    ("citation", include_bytes!("../icons/lucide/quote.svg")),
    ("clear", include_bytes!("../icons/lucide/eraser.svg")),
    ("wordcraft.close", include_bytes!("../icons/lucide/x.svg")),
    ("closeOutline", include_bytes!("../icons/lucide/x-square.svg")),
    ("colWidth", include_bytes!("../icons/colWidth.svg")),
    ("colors", include_bytes!("../icons/lucide/palette.svg")),
    ("columns", include_bytes!("../icons/lucide/columns-2.svg")),
    ("combine", include_bytes!("../icons/combine.svg")),
    ("comment", include_bytes!("../icons/lucide/message-square.svg")),
    ("compare", include_bytes!("../icons/lucide/git-compare.svg")),
    ("wordcraft.copy", include_bytes!("../icons/lucide/copy.svg")),
    ("coverPage", include_bytes!("../icons/lucide/book-open.svg")),
    ("wordcraft.crop", include_bytes!("../icons/crop.svg")),
    ("crossRef", include_bytes!("../icons/lucide/link-2.svg")),
    ("cut", include_bytes!("../icons/lucide/scissors.svg")),
    ("darkMode", include_bytes!("../icons/lucide/moon.svg")),
    ("dataLabels", include_bytes!("../icons/dataLabels.svg")),
    ("dateTime", include_bytes!("../icons/lucide/calendar-clock.svg")),
    ("deleteComment", include_bytes!("../icons/lucide/message-square-x.svg")),
    ("deleteTable", include_bytes!("../icons/deleteTable.svg")),
    ("demote", include_bytes!("../icons/demote.svg")),
    ("designMode", include_bytes!("../icons/lucide/pencil-ruler.svg")),
    ("dictate", include_bytes!("../icons/lucide/mic.svg")),
    ("distributeCols", include_bytes!("../icons/distributeCols.svg")),
    ("distributeRows", include_bytes!("../icons/distributeRows.svg")),
    ("docPrefs", include_bytes!("../icons/lucide/file-cog.svg")),
    ("documentTemplate", include_bytes!("../icons/lucide/file-text.svg")),
    ("draft", include_bytes!("../icons/lucide/file-pen.svg")),
    ("draw", include_bytes!("../icons/draw.svg")),
    ("drawTable", include_bytes!("../icons/drawTable.svg")),
    ("dropCap", include_bytes!("../icons/lucide/letter-text.svg")),
    ("dropdown", include_bytes!("../icons/dropdown.svg")),
    ("editRecipients", include_bytes!("../icons/editRecipients.svg")),
    ("aiveCheck", include_bytes!("../icons/aiveCheck.svg")),
    ("aiveColumns", include_bytes!("../icons/aiveColumns.svg")),
    ("aiveEvidence", include_bytes!("../icons/aiveEvidence.svg")),
    ("aiveStart", include_bytes!("../icons/aiveStart.svg")),
    ("aiveSuggest", include_bytes!("../icons/aiveSuggest.svg")),
    ("aiveVersions", include_bytes!("../icons/aiveVersions.svg")),
    ("editor", include_bytes!("../icons/lucide/spell-check.svg")),
    ("effects", include_bytes!("../icons/lucide/sparkles.svg")),
    ("effectsDesign", include_bytes!("../icons/effectsDesign.svg")),
    ("enclose", include_bytes!("../icons/lucide/circle-dot.svg")),
    ("endnote", include_bytes!("../icons/lucide/list-end.svg")),
    ("envelope", include_bytes!("../icons/envelope.svg")),
    ("equation", include_bytes!("../icons/lucide/sigma.svg")),
    ("wordcraft.eraser", include_bytes!("../icons/eraser.svg")),
    ("export", include_bytes!("../icons/lucide/file-output.svg")),
    ("wordcraft.file", include_bytes!("../icons/file.svg")),
    ("find", include_bytes!("../icons/lucide/search.svg")),
    ("finish", include_bytes!("../icons/finish.svg")),
    ("first", include_bytes!("../icons/first.svg")),
    ("fitOnePage", include_bytes!("../icons/lucide/fold-vertical.svg")),
    ("focus", include_bytes!("../icons/lucide/focus.svg")),
    ("wordcraft.folder", include_bytes!("../icons/folder.svg")),
    ("fontMissing", include_bytes!("../icons/lucide/file-warning.svg")),
    ("fontcolor", include_bytes!("../icons/lucide/baseline.svg")),
    ("fontdialog", include_bytes!("../icons/fontdialog.svg")),
    ("fonts", include_bytes!("../icons/fonts.svg")),
    ("footer", include_bytes!("../icons/lucide/panel-bottom.svg")),
    ("footnote", include_bytes!("../icons/lucide/superscript.svg")),
    ("formula", include_bytes!("../icons/formula.svg")),
    ("fullScreen", include_bytes!("../icons/lucide/maximize.svg")),
    ("greetingLine", include_bytes!("../icons/greetingLine.svg")),
    ("gridlines", include_bytes!("../icons/lucide/grid-3x3.svg")),
    ("group", include_bytes!("../icons/lucide/group.svg")),
    ("grow", include_bytes!("../icons/lucide/a-arrow-up.svg")),
    ("header", include_bytes!("../icons/lucide/panel-top.svg")),
    ("help", include_bytes!("../icons/lucide/circle-help.svg")),
    ("hideInk", include_bytes!("../icons/lucide/eye-off.svg")),
    ("highlight", include_bytes!("../icons/lucide/highlighter.svg")),
    ("highlightFields", include_bytes!("../icons/highlightFields.svg")),
    ("highlightNoColor", include_bytes!("../icons/highlightNoColor.svg")),
    ("homeFolder", include_bytes!("../icons/homeFolder.svg")),
    ("hyphenation", include_bytes!("../icons/lucide/minus.svg")),
    ("icons", include_bytes!("../icons/icons.svg")),
    ("immersive", include_bytes!("../icons/lucide/book-open-text.svg")),
    ("indent", include_bytes!("../icons/lucide/indent-increase.svg")),
    ("indentLeft", include_bytes!("../icons/indentLeft.svg")),
    ("indentRight", include_bytes!("../icons/indentRight.svg")),
    ("index", include_bytes!("../icons/lucide/list-ordered.svg")),
    ("wordcraft.info", include_bytes!("../icons/lucide/info.svg")),
    ("inkToMath", include_bytes!("../icons/inkToMath.svg")),
    ("inkToShape", include_bytes!("../icons/inkToShape.svg")),
    ("insertAbove", include_bytes!("../icons/insertAbove.svg")),
    ("insertBelow", include_bytes!("../icons/insertBelow.svg")),
    ("insertLeft", include_bytes!("../icons/insertLeft.svg")),
    ("insertRight", include_bytes!("../icons/insertRight.svg")),
    ("interfaceTheme", include_bytes!("../icons/lucide/sun-moon.svg")),
    ("italic", include_bytes!("../icons/lucide/italic.svg")),
    ("justify", include_bytes!("../icons/lucide/align-justify.svg")),
    ("labels", include_bytes!("../icons/labels.svg")),
    ("language", include_bytes!("../icons/lucide/languages.svg")),
    ("wordcraft.lasso", include_bytes!("../icons/lasso.svg")),
    ("last", include_bytes!("../icons/last.svg")),
    ("launcher", include_bytes!("../icons/lucide/square-arrow-out-down-right.svg")),
    ("legend", include_bytes!("../icons/legend.svg")),
    ("lineNumbers", include_bytes!("../icons/lucide/list-ordered.svg")),
    ("lineSpacing", include_bytes!("../icons/lucide/arrow-down-up.svg")),
    ("wordcraft.link", include_bytes!("../icons/lucide/link.svg")),
    ("macros", include_bytes!("../icons/lucide/square-terminal.svg")),
    ("mailMerge", include_bytes!("../icons/mailMerge.svg")),
    ("margins", include_bytes!("../icons/lucide/square-dashed.svg")),
    ("markCitation", include_bytes!("../icons/lucide/quote.svg")),
    ("markEntry", include_bytes!("../icons/lucide/tag.svg")),
    ("markdownSource", include_bytes!("../icons/lucide/file-code.svg")),
    ("markup", include_bytes!("../icons/lucide/message-square-dot.svg")),
    ("matchFields", include_bytes!("../icons/matchFields.svg")),
    ("merge", include_bytes!("../icons/merge.svg")),
    ("mergeField", include_bytes!("../icons/mergeField.svg")),
    ("wordcraft.minus", include_bytes!("../icons/lucide/minus.svg")),
    ("models3d", include_bytes!("../icons/models3d.svg")),
    ("wordcraft.more", include_bytes!("../icons/lucide/ellipsis.svg")),
    ("multilevel", include_bytes!("../icons/lucide/list-tree.svg")),
    ("multiplePages", include_bytes!("../icons/lucide/copy.svg")),
    ("navPane", include_bytes!("../icons/lucide/panel-left.svg")),
    ("newComment", include_bytes!("../icons/lucide/message-square-plus.svg")),
    ("newWindow", include_bytes!("../icons/lucide/app-window.svg")),
    ("next", include_bytes!("../icons/next.svg")),
    ("nextChange", include_bytes!("../icons/lucide/arrow-right-to-line.svg")),
    ("nextComment", include_bytes!("../icons/lucide/message-square-more.svg")),
    ("nextFootnote", include_bytes!("../icons/nextFootnote.svg")),
    ("numbering", include_bytes!("../icons/lucide/list-ordered.svg")),
    ("object", include_bytes!("../icons/object.svg")),
    ("onePage", include_bytes!("../icons/lucide/file.svg")),
    ("onlinePicture", include_bytes!("../icons/onlinePicture.svg")),
    ("wordcraft.open", include_bytes!("../icons/open.svg")),
    ("options", include_bytes!("../icons/options.svg")),
    ("orientation", include_bytes!("../icons/lucide/rectangle-vertical.svg")),
    ("outdent", include_bytes!("../icons/lucide/indent-decrease.svg")),
    ("outline", include_bytes!("../icons/lucide/list-collapse.svg")),
    ("outlineBody", include_bytes!("../icons/lucide/pilcrow.svg")),
    ("outlineCollapse", include_bytes!("../icons/lucide/chevrons-down-up.svg")),
    ("outlineDemote", include_bytes!("../icons/lucide/arrow-right.svg")),
    ("outlineDown", include_bytes!("../icons/lucide/arrow-down.svg")),
    ("outlineExpand", include_bytes!("../icons/lucide/chevrons-up-down.svg")),
    ("outlinePromote", include_bytes!("../icons/lucide/arrow-left.svg")),
    ("outlineTop", include_bytes!("../icons/lucide/chevrons-left.svg")),
    ("outlineUp", include_bytes!("../icons/lucide/arrow-up.svg")),
    ("pageBorders", include_bytes!("../icons/pageBorders.svg")),
    ("pageBreak", include_bytes!("../icons/lucide/separator-horizontal.svg")),
    ("pageColor", include_bytes!("../icons/lucide/paint-bucket.svg")),
    ("pageNumber", include_bytes!("../icons/lucide/hash.svg")),
    ("pageWidth", include_bytes!("../icons/lucide/move-horizontal.svg")),
    ("painter", include_bytes!("../icons/lucide/paintbrush.svg")),
    ("paraSpacing", include_bytes!("../icons/paraSpacing.svg")),
    ("pastCitation", include_bytes!("../icons/pastCitation.svg")),
    ("paste", include_bytes!("../icons/lucide/clipboard-paste.svg")),
    ("pen", include_bytes!("../icons/pen.svg")),
    ("wordcraft.pencil", include_bytes!("../icons/lucide/pencil.svg")),
    ("phonetic", include_bytes!("../icons/phonetic.svg")),
    ("picture", include_bytes!("../icons/lucide/image.svg")),
    ("wordcraft.pilcrow", include_bytes!("../icons/lucide/pilcrow.svg")),
    ("wordcraft.pin", include_bytes!("../icons/pin.svg")),
    ("wordcraft.plus", include_bytes!("../icons/lucide/plus.svg")),
    ("position", include_bytes!("../icons/lucide/move.svg")),
    ("prevChange", include_bytes!("../icons/lucide/arrow-left-to-line.svg")),
    ("prevComment", include_bytes!("../icons/lucide/message-square-reply.svg")),
    ("preview", include_bytes!("../icons/preview.svg")),
    ("previous", include_bytes!("../icons/previous.svg")),
    ("print", include_bytes!("../icons/lucide/printer.svg")),
    ("printLayout", include_bytes!("../icons/lucide/file-text.svg")),
    ("promote", include_bytes!("../icons/promote.svg")),
    ("properties", include_bytes!("../icons/lucide/sliders-horizontal.svg")),
    ("protect", include_bytes!("../icons/protect.svg")),
    ("quickParts", include_bytes!("../icons/lucide/blocks.svg")),
    ("readAloud", include_bytes!("../icons/lucide/volume-2.svg")),
    ("readMode", include_bytes!("../icons/lucide/book-open.svg")),
    ("recipients", include_bytes!("../icons/recipients.svg")),
    ("recover", include_bytes!("../icons/recover.svg")),
    ("wordcraft.redo", include_bytes!("../icons/lucide/redo-2.svg")),
    ("reject", include_bytes!("../icons/lucide/x.svg")),
    ("repeatHeader", include_bytes!("../icons/repeatHeader.svg")),
    ("replace", include_bytes!("../icons/lucide/replace.svg")),
    ("replay", include_bytes!("../icons/replay.svg")),
    ("replayForward", include_bytes!("../icons/replayForward.svg")),
    ("replayPause", include_bytes!("../icons/replayPause.svg")),
    ("replayPlay", include_bytes!("../icons/replayPlay.svg")),
    ("replayRewind", include_bytes!("../icons/replayRewind.svg")),
    ("researcher", include_bytes!("../icons/lucide/book-search.svg")),
    ("resetGraphic", include_bytes!("../icons/resetGraphic.svg")),
    ("resolve", include_bytes!("../icons/resolve.svg")),
    ("restrict", include_bytes!("../icons/lucide/lock.svg")),
    ("reviewingPane", include_bytes!("../icons/lucide/panel-right.svg")),
    ("rotate", include_bytes!("../icons/rotate.svg")),
    ("rowHeight", include_bytes!("../icons/rowHeight.svg")),
    ("wordcraft.ruler", include_bytes!("../icons/lucide/ruler.svg")),
    ("rules", include_bytes!("../icons/rules.svg")),
    ("wordcraft.save", include_bytes!("../icons/lucide/save.svg")),
    ("saveAs", include_bytes!("../icons/lucide/save-all.svg")),
    ("screenshot", include_bytes!("../icons/screenshot.svg")),
    ("wordcraft.search", include_bytes!("../icons/lucide/search.svg")),
    ("select", include_bytes!("../icons/lucide/mouse-pointer-2.svg")),
    ("selectTable", include_bytes!("../icons/selectTable.svg")),
    ("selectionPane", include_bytes!("../icons/lucide/layers.svg")),
    ("sendBackward", include_bytes!("../icons/lucide/send-to-back.svg")),
    ("setDefault", include_bytes!("../icons/setDefault.svg")),
    ("shading", include_bytes!("../icons/lucide/paint-bucket.svg")),
    ("shadingNoBar", include_bytes!("../icons/shadingNoBar.svg")),
    ("shape.arrow", include_bytes!("../icons/shape.arrow.svg")),
    ("shape.curvedArrowConnector", include_bytes!("../icons/shape.curvedArrowConnector.svg")),
    ("shape.curvedConnector", include_bytes!("../icons/shape.curvedConnector.svg")),
    ("shape.diamond", include_bytes!("../icons/shape.diamond.svg")),
    ("shape.elbowArrowConnector", include_bytes!("../icons/shape.elbowArrowConnector.svg")),
    ("shape.elbowConnector", include_bytes!("../icons/shape.elbowConnector.svg")),
    ("shape.ellipse", include_bytes!("../icons/shape.ellipse.svg")),
    ("shape.heart", include_bytes!("../icons/shape.heart.svg")),
    ("shape.line", include_bytes!("../icons/shape.line.svg")),
    ("shape.rectangle", include_bytes!("../icons/shape.rectangle.svg")),
    ("shape.roundedRectangle", include_bytes!("../icons/shape.roundedRectangle.svg")),
    ("shape.star", include_bytes!("../icons/shape.star.svg")),
    ("shape.straightArrowConnector", include_bytes!("../icons/shape.straightArrowConnector.svg")),
    ("shape.straightConnector", include_bytes!("../icons/shape.straightConnector.svg")),
    ("shape.triangle", include_bytes!("../icons/shape.triangle.svg")),
    ("shapeEffects", include_bytes!("../icons/shapeEffects.svg")),
    ("shapes", include_bytes!("../icons/lucide/shapes.svg")),
    ("share", include_bytes!("../icons/lucide/share-2.svg")),
    ("showComments", include_bytes!("../icons/lucide/messages-square.svg")),
    ("showNotes", include_bytes!("../icons/showNotes.svg")),
    ("shrink", include_bytes!("../icons/lucide/a-arrow-down.svg")),
    ("sideBySide", include_bytes!("../icons/lucide/columns-2.svg")),
    ("sideToSide", include_bytes!("../icons/lucide/move-horizontal.svg")),
    ("signature", include_bytes!("../icons/signature.svg")),
    ("size", include_bytes!("../icons/lucide/scaling.svg")),
    ("smartArt", include_bytes!("../icons/smartArt.svg")),
    ("smartArtColors", include_bytes!("../icons/smartArtColors.svg")),
    ("smartArtLayouts", include_bytes!("../icons/smartArtLayouts.svg")),
    ("sort", include_bytes!("../icons/lucide/arrow-down-a-z.svg")),
    ("sources", include_bytes!("../icons/lucide/library-big.svg")),
    ("spaceAfter", include_bytes!("../icons/spaceAfter.svg")),
    ("spaceBefore", include_bytes!("../icons/spaceBefore.svg")),
    ("spelling", include_bytes!("../icons/lucide/spell-check-2.svg")),
    ("wordcraft.split", include_bytes!("../icons/lucide/split.svg")),
    ("splitCells", include_bytes!("../icons/splitCells.svg")),
    ("splitTable", include_bytes!("../icons/splitTable.svg")),
    ("strike", include_bytes!("../icons/lucide/strikethrough.svg")),
    ("styles", include_bytes!("../icons/lucide/type.svg")),
    ("stylesPane", include_bytes!("../icons/stylesPane.svg")),
    ("subscript", include_bytes!("../icons/lucide/subscript.svg")),
    ("superscript", include_bytes!("../icons/lucide/superscript.svg")),
    ("switchWindows", include_bytes!("../icons/lucide/app-window-mac.svg")),
    ("symbol", include_bytes!("../icons/lucide/omega.svg")),
    ("syncScroll", include_bytes!("../icons/lucide/arrow-down-up.svg")),
    ("table", include_bytes!("../icons/lucide/table.svg")),
    ("tableOfAuthorities", include_bytes!("../icons/lucide/scale.svg")),
    ("tableOfFigures", include_bytes!("../icons/tableOfFigures.svg")),
    ("tableStyleOptions", include_bytes!("../icons/tableStyleOptions.svg")),
    ("tableStyles", include_bytes!("../icons/tableStyles.svg")),
    ("textBox", include_bytes!("../icons/lucide/text-cursor.svg")),
    ("textBoxLink", include_bytes!("../icons/textBoxLink.svg")),
    ("textBoxUnlink", include_bytes!("../icons/textBoxUnlink.svg")),
    ("textDirection", include_bytes!("../icons/textDirection.svg")),
    ("textFill", include_bytes!("../icons/textFill.svg")),
    ("textLtr", include_bytes!("../icons/textLtr.svg")),
    ("textOutline", include_bytes!("../icons/textOutline.svg")),
    ("textPane", include_bytes!("../icons/textPane.svg")),
    ("textRtl", include_bytes!("../icons/textRtl.svg")),
    ("themes", include_bytes!("../icons/themes.svg")),
    ("thesaurus", include_bytes!("../icons/lucide/book-a.svg")),
    ("thickness", include_bytes!("../icons/thickness.svg")),
    ("toText", include_bytes!("../icons/toText.svg")),
    ("toc", include_bytes!("../icons/lucide/table-of-contents.svg")),
    ("trackChanges", include_bytes!("../icons/lucide/file-diff.svg")),
    ("transform", include_bytes!("../icons/transform.svg")),
    ("translate", include_bytes!("../icons/lucide/languages.svg")),
    ("underline", include_bytes!("../icons/lucide/underline.svg")),
    ("wordcraft.undo", include_bytes!("../icons/undo.svg")),
    ("unlinkCitations", include_bytes!("../icons/unlinkCitations.svg")),
    ("update", include_bytes!("../icons/lucide/refresh-cw.svg")),
    ("updateTable", include_bytes!("../icons/lucide/refresh-ccw.svg")),
    ("user", include_bytes!("../icons/user.svg")),
    ("vertical", include_bytes!("../icons/lucide/arrow-down-narrow-wide.svg")),
    ("video", include_bytes!("../icons/video.svg")),
    ("watermark", include_bytes!("../icons/watermark.svg")),
    ("webLayout", include_bytes!("../icons/lucide/globe.svg")),
    ("wordArt", include_bytes!("../icons/lucide/type-outline.svg")),
    ("wordCount", include_bytes!("../icons/lucide/hash.svg")),
    ("wrapText", include_bytes!("../icons/wrapText.svg")),
    ("zoom", include_bytes!("../icons/lucide/zoom-in.svg")),
    ("zoom100", include_bytes!("../icons/lucide/scan.svg")),
    ("zoomIn", include_bytes!("../icons/lucide/zoom-in.svg")),
    ("zoomOut", include_bytes!("../icons/lucide/zoom-out.svg")),
];

/// The app icon set. Every document is drawn with the pen width 1.25 of the 20-unit view box,
/// which the framework scales to its own stroke. The Format Painter's yellow bar is a fill drawn
/// under the icon, so its outline keeps its full stroke instead of the fixed layer covering it.
pub static WORDCRAFT_ICONS: AppIcons = AppIcons::new("wordcraft", Some(1.25), WORDCRAFT_ICONS_TABLE).with_fills(&[(
    "painter",
    include_bytes!("../icons/painter-fill.svg"),
    [0xF2, 0xC8, 0x11, 0xFF],
)]);

/// Registers the app icon set beside the framework's catalog; runs before the first pass.
pub fn register() {
    register_app_icons(&WORDCRAFT_ICONS);
}

/// The app icons whose names the framework's catalog also has. The catalog wins a clash, so the
/// app registers its own drawings of these as `wordcraft.<name>`, and [`id`] names them so.
/// The icon art's fixed inks, the same in every theme: the red, green, orange and pink the SVG
/// icon set draws with (`icons/*.svg`), and the soft shadow under the Text Effects letter. The
/// text-drawn glyphs (`glyphs.rs`) take theirs from here; every other ink comes from the theme.
pub(crate) const ART_RED: Color32 = Color32::from_rgb(0xD1, 0x3B, 0x3B);
pub(crate) const ART_GREEN: Color32 = Color32::from_rgb(0x2E, 0x8B, 0x57);
pub(crate) const ART_ORANGE: Color32 = Color32::from_rgb(0xE0, 0x7B, 0x1F);
pub(crate) const ART_PINK: Color32 = Color32::from_rgb(0xE8, 0x6F, 0xA0);
pub(crate) const ART_SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 40);

const OWN_OVER_CATALOG: &[(&str, &str)] = &[
    ("bookmark", "wordcraft.bookmark"),
    ("check", "wordcraft.check"),
    ("close", "wordcraft.close"),
    ("copy", "wordcraft.copy"),
    ("crop", "wordcraft.crop"),
    ("eraser", "wordcraft.eraser"),
    ("file", "wordcraft.file"),
    ("folder", "wordcraft.folder"),
    ("info", "wordcraft.info"),
    ("lasso", "wordcraft.lasso"),
    ("link", "wordcraft.link"),
    ("minus", "wordcraft.minus"),
    ("more", "wordcraft.more"),
    ("open", "wordcraft.open"),
    ("pencil", "wordcraft.pencil"),
    ("pilcrow", "wordcraft.pilcrow"),
    ("pin", "wordcraft.pin"),
    ("plus", "wordcraft.plus"),
    ("redo", "wordcraft.redo"),
    ("ruler", "wordcraft.ruler"),
    ("save", "wordcraft.save"),
    ("search", "wordcraft.search"),
    ("split", "wordcraft.split"),
    ("undo", "wordcraft.undo"),
];

/// The icon WordCraft draws for `name`: its own drawing where the framework's catalog has the
/// same name, else `name` itself.
pub fn id(name: &'static str) -> IconId {
    match OWN_OVER_CATALOG.iter().find(|(plain, _)| *plain == name) {
        Some((_, own)) => IconId::new(own),
        None => IconId::new(name),
    }
}

/// The icon `name` shows in a ribbon button or group: the icon is drawn as text in the interface font
/// when it shows a letter or a symbol (see `glyphs`), else it is the SVG document of [`id`].
pub fn spec(name: &'static str) -> IconSpec<'static> {
    match glyphs::ICONS.iter().find(|icon| icon.0 == name) {
        Some(icon) => IconSpec::glyph(icon),
        None => IconSpec::svg(id(name)),
    }
}

/// The icon a command's button shows outside its own ribbon group (custom groups, the Quick
/// Access Toolbar): the one its ribbon button uses, which is usually named after the id's last
/// part. A name the set doesn't have draws the framework's fallback tile.
pub fn for_command(id: &str) -> IconSpec<'static> {
    const ICONS: &[(&str, &str)] = &[
        ("arrange.wrap", "wrapText"),
        ("draw.highlighter", "highlight"),
        ("format.border", "charborder"),
        ("format.color", "fontcolor"),
        ("format.growFont", "grow"),
        ("format.shrinkFont", "shrink"),
        ("format.strikethrough", "strike"),
        ("format.highlight", "highlight"),
        ("insert.signatureLine", "signature"),
        ("mailings.envelopes", "envelope"),
        ("mailings.insertField", "mergeField"),
        ("para.ltr", "textLtr"),
        ("para.rtl", "textRtl"),
        ("para.bullets", "bullets"),
        ("para.numbering", "numbering"),
        ("table.insertRowAbove", "insertAbove"),
        ("view.commentsPane", "showComments"),
        ("view.marks", "pilcrow"),
        ("edit.repeat", "redo"),
        ("file.new", "blankPage"),
        ("tools.customizeRibbon", "more"),
    ];
    let name: Cow<'static, str> = match ICONS.iter().find(|(c, _)| *c == id) {
        Some((_, icon)) => Cow::Borrowed(icon),
        None => Cow::Owned(id.rsplit('.').next().unwrap_or(id).to_owned()),
    };
    // A text glyph is found by the plain name (`pilcrow`); the app's own SVG of a catalog name
    // (`wordcraft.pilcrow`) applies only to the SVG fallback.
    if let Some(icon) = glyphs::ICONS.iter().find(|icon| icon.0 == name) {
        return IconSpec::glyph(icon);
    }
    match OWN_OVER_CATALOG.iter().find(|(plain, _)| *plain == name) {
        Some((_, own)) => IconSpec::svg(IconId::new(own)),
        None => IconSpec::svg(IconId::from(name)),
    }
}

/// An Insert › Icons library icon as a value glyph, drawn from the same path data the inserted
/// picture is rendered from (`wordcraft_render::icon_lib`).
#[derive(craft::ui::contract::MemoProps)]
pub struct LibraryGlyph {
    #[memo_props(address = "library icons are items of the static `ICONS`")]
    icon: &'static wordcraft_render::icon_lib::Icon,
}

/// The glyph of a library icon; bind it to a local so `IconSpec::glyph(&glyph)` can borrow it.
pub fn library_glyph(icon: &'static wordcraft_render::icon_lib::Icon) -> impl Glyph {
    LibraryGlyph { icon }
}

impl Glyph for LibraryGlyph {
    fn paint(&self, p: &Painter, _tokens: &UiTokens, r: Rect, c: Color32, _mirrored: bool) {
        use wordcraft_render::icon_lib::{GRID, STROKE};
        let s = r.width().min(r.height()) / GRID;
        let o = r.center() - vec2(GRID / 2.0 * s, GRID / 2.0 * s);
        let stroke = Stroke::new(STROKE * s, c);
        for piece in self.icon.pieces() {
            let pts: Vec<Pos2> = piece.points.iter().map(|q| pos2(o.x + q[0] * s, o.y + q[1] * s)).collect();
            if piece.fill {
                p.add(Shape::convex_polygon(pts, c, Stroke::NONE));
            } else if piece.closed {
                p.add(Shape::closed_line(pts, stroke));
            } else {
                // Round caps, as on the inserted picture.
                for end in [pts.first(), pts.last()].into_iter().flatten() {
                    p.circle_filled(*end, stroke.width / 2.0, c);
                }
                p.add(Shape::line(pts, stroke));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #7694: Bold, Italic and Underline draw their filled SVGs while the other letter icons beside them are
    /// drawn as text.
    #[test]
    fn bold_italic_and_underline_are_svgs_beside_the_text_letters() {
        use craft::ui::primitives::IconSource;
        for name in ["bold", "italic", "underline"] {
            assert!(matches!(spec(name).source, IconSource::Svg(_)), "{name} should draw its SVG");
        }
        assert!(matches!(spec("strike").source, IconSource::Glyph(_)));
    }

    /// The numbers of the outline path's `d` attribute, in order (the arrow's paths are only M, L, Z). The
    /// icon fills the tail and the head as two translucent paths and ends with the stroked outline of the
    /// whole arrow, which is the last.
    fn path_points(svg: &str) -> Vec<(f32, f32)> {
        let d = svg.split(" d=\"").last().and_then(|rest| rest.split('"').next()).expect("the arrow has a path");
        let nums: Vec<f32> = d
            .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .filter(|t| !t.is_empty())
            .map(|t| t.parse().expect("a number"))
            .collect();
        nums.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect()
    }

    /// Every app drawing is registered under a name the framework's catalog does not have, so none
    /// is refused and replaced by the catalog's icon of the same name.
    #[test]
    fn no_app_icon_is_shadowed_by_the_catalog() {
        let catalog = craft::ui::primitives::icon_names();
        let names: Vec<&str> = WORDCRAFT_ICONS.icons.iter().map(|(name, _)| *name).collect();
        let shadowed: Vec<&&str> = names.iter().filter(|name| catalog.binary_search(name).is_ok()).collect();
        assert!(shadowed.is_empty(), "the catalog has these names: {shadowed:?}");
        for (plain, own) in OWN_OVER_CATALOG {
            assert!(names.contains(own), "{own} is not registered");
            assert_eq!(id(plain).name(), *own);
        }
        let undo = match for_command("edit.undo").source {
            craft::ui::primitives::IconSource::Svg(id) => id.name().to_owned(),
            _ => String::new(),
        };
        assert_eq!(undo, "wordcraft.undo");
    }

    /// QAT and custom-group buttons draw `view.marks` as the pilcrow text glyph, as the ribbon does, not the
    /// app's SVG of the same name.
    #[test]
    fn for_command_picks_the_text_glyph_before_the_own_svg() {
        assert!(matches!(for_command("view.marks").source, craft::ui::primitives::IconSource::Glyph(_)));
    }

    /// #6768: the Insert › Shapes Arrow tile is the block arrow that tile inserts, outlined as the
    /// document draws it, not a thin line with a head.
    #[test]
    fn the_arrow_tile_is_the_block_arrow_it_inserts() {
        let (_, bytes) = WORDCRAFT_ICONS.icons.iter().find(|(name, _)| *name == "shape.arrow").expect("shape.arrow is registered");
        let svg = std::str::from_utf8(bytes).expect("an SVG document is text");
        let got = path_points(svg);
        let want = wordcraft_doc::wrap::arrow_outline(wordcraft_doc::para::ShapeKind::Arrow, 14.0, 10.0);
        assert_eq!(got.len(), want.len(), "{got:?}");
        for ((x, y), (u, v)) in got.iter().zip(want) {
            let (ex, ey) = (3.0 + u * 14.0, 5.0 + v * 10.0);
            assert!((x - ex).abs() < 0.05 && (y - ey).abs() < 0.05, "({x}, {y}) vs ({ex}, {ey})");
        }
    }

    /// #7149 item 8: every icon name the UI source gives a button, group or menu exists in the app set or the
    /// catalog; a name that does not paints nothing. Names built at run time are not found here.
    #[test]
    fn every_icon_name_the_ui_uses_resolves() {
        fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    rs_files(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(path);
                }
            }
        }
        register();
        let mut files = Vec::new();
        rs_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
        let (mut seen, mut missing, mut svg_only) = (0, Vec::new(), Vec::new());
        for file in files.iter().filter(|f| !f.ends_with("icons.rs")) {
            let text = std::fs::read_to_string(file).unwrap_or_default();
            for call in ["IconId::new(\"", "icons::id(\"", "icons::spec(\""] {
                for part in text.split(call).skip(1) {
                    let Some(name) = part.split('"').next() else { continue };
                    seen += 1;
                    // A text glyph resolves only through `icons::spec`; the SVG-only calls draw its SVG instead.
                    if call != "icons::spec(\"" && glyphs::ICONS.iter().any(|g| g.0 == name) {
                        svg_only.push(format!("{name} ({}): use icons::spec", file.display()));
                        continue;
                    }
                    let known = match call {
                        "IconId::new(\"" => craft::ui::primitives::has_icon(&IconId::from(Cow::Owned(name.to_owned()))),
                        _ => {
                            glyphs::ICONS.iter().any(|g| g.0 == name)
                                || craft::ui::primitives::has_icon(&match OWN_OVER_CATALOG.iter().find(|(p, _)| *p == name) {
                                    Some((_, own)) => IconId::new(own),
                                    None => IconId::from(Cow::Owned(name.to_owned())),
                                })
                        }
                    };
                    if !known {
                        missing.push(format!("{name} ({})", file.display()));
                    }
                }
            }
        }
        assert!(seen > 200, "the scan found only {seen} names");
        assert!(missing.is_empty(), "icons used but not in the app set or the catalog: {missing:?}");
        assert!(svg_only.is_empty(), "text glyphs passed through the SVG-only IconId::new / icons::id: {svg_only:?}");
    }

    /// #7317: the `fitOnePage` app icon is a document the registry resolves and the rasteriser draws.
    /// A document the engine fails to parse or draw gives no texture, and so no shape: the tile would
    /// be blank. The pre-#7101 test painted the hand-written vector path; this checks the same icon
    /// through the SVG set that replaced it.
    #[test]
    fn fit_one_page_icon_paints_without_panic() {
        const KEY: &str = "fitOnePage";
        use craft::theme::{Contrast, Mode};
        use craft::ui::primitives::{Draw, DrawEnv, PaintRecord};
        use craft::ui::testing::{Frames, style};

        register();
        let tokens = style::tokens(Mode::Light, Contrast::Standard);
        let record = std::cell::RefCell::new(PaintRecord::default());
        let mut frames = Frames::new();
        let shapes = frames.frame_shapes(|ui| {
            let env =
                DrawEnv { tokens: &tokens, direction: craft::i18n::Direction::Ltr, ink: craft::ui::style::Ink::OnPanel, mark: Default::default() };
            let icon = IconSpec::svg(IconId::new(KEY));
            Draw::new(ui.painter(), &record, env).icon(Rect::from_min_size(Pos2::ZERO, egui::vec2(20.0, 20.0)), &icon);
        });
        assert!(!shapes.is_empty(), "{KEY} icon must paint");
    }
}
