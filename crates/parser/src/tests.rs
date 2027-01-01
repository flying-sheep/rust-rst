use pest::consumes_to;
use pest::parses_to;

use crate::pest_rst::{RstParser, Rule};
#[test]
fn plain() {
    parses_to! {
        parser: RstParser,
        input: "line\n",
        rule: Rule::paragraph,
        tokens: [
            paragraph(0, 4, [
                str(0, 4)
            ])
        ]
    };
}

#[test]
fn emph_only() {
    parses_to! {
        parser: RstParser,
        input: "*emphasis*",
        rule: Rule::emph_outer,
        tokens: [
            emph(1, 9, [str_nested(1, 9)])
        ]
    };
}

#[test]
fn emph() {
    parses_to! {
        parser: RstParser,
        input: "line *with markup*\n",
        rule: Rule::paragraph,
        tokens: [
            paragraph(0, 18, [
                str(0, 5),
                emph(6, 17, [str_nested(6, 17)]),
            ])
        ]
    };
}

#[test]
fn no_markup_inside_words() {
    parses_to! {
        parser: RstParser,
        input: "2*3*4 a**b**c d``e``f *g*h **i**j ``k``l (*m*)\n",
        rule: Rule::paragraph,
        tokens: [
            paragraph(0, 46, [
                str(0, 42),
                emph(43, 44, [str_nested(43, 44)]),
                str(45, 46),
            ])
        ]
    };
}

// TODO: escaped chars

#[test]
fn title() {
    parses_to! {
        parser: RstParser,
        input: "\
Title
=====
",
        rule: Rule::title,
        tokens: [
            title(0, 12, [ title_single(0, 12, [
                line(0, 6, [ str(0, 5) ]),
                adornments(6, 11),
            ]) ])
        ]
    };
}

#[test]
fn title_overline() {
    parses_to! {
        parser: RstParser,
        input: "\
-----
Title
-----
",
        rule: Rule::title,
        tokens: [
            title(0, 17, [ title_double(0, 17, [
                adornments(0, 5),
                line(6, 12, [ str(6, 11) ]),
            ]) ])
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn two_targets() {
    parses_to! {
        parser: RstParser,
        input: "\
.. _a: http://example.com
.. _`b_`: https://example.org
",
        rule: Rule::document,
        tokens: [
            target(0, 26, [
                target_name_uq(4, 5),
                link_target(7, 25),
            ]),
            target(26, 56, [
                target_name_qu(31, 33),
                link_target(36, 55),
            ]),
        ]
    };
}

#[test]
fn footnote() {
    parses_to! {
        parser: RstParser,
        input: ".. [#] A\n",
        rule: Rule::footnote,
        tokens: [
            footnote(0, 9, [
                footnote_label(4, 5),
                paragraph(7, 8, [ str(7, 8) ]),
            ]),
        ]
    };
}

#[test]
fn footnotes() {
    parses_to! {
        parser: RstParser,
        input: "\
.. [#] A
.. [#b] B
   More

.. [32] C
",
        rule: Rule::document,
        tokens: [
            footnote(0, 9, [
                footnote_label(4, 5),
                paragraph(7, 8, [ str(7, 8) ]),
            ]),
            footnote(9, 28, [
                footnote_label(13, 15),
                paragraph(17, 27, [ str(17, 18), ws_newline(18, 19), str(22, 26) ]),
            ]),
            footnote(28, 38, [
                footnote_label(32, 34),
                paragraph(36, 37, [ str(36, 37) ]),
            ]),
        ]
    };
}

#[test]
fn footnote_refs() {
    parses_to! {
        parser: RstParser,
        input: "A-[#one]_ and [#]_ and [*]_.",
        rule: Rule::document,
        tokens: [
            paragraph(0, 28, [
                str(0, 2),
                footnote_reference(2, 9, [ footnote_label(3, 7) ]),
                str(9, 14),
                footnote_reference(14, 18, [ footnote_label(15, 16) ]),
                str(18, 23),
                footnote_reference(23, 27, [ footnote_label(24, 25) ]),
                str(27, 28),
            ]),
        ]
    };
}

#[test]
fn inline_code_literal_with_underscore() {
    parses_to! {
        parser: RstParser,
        input: "``NAME_WITH_UNDERSCORE``",
        rule: Rule::inline,
        tokens: [
            literal(2, 22),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn admonitions() {
    parses_to! {
        parser: RstParser,
        input: "\
.. note::
   Just next line
.. admonition:: In line title

   Next line

.. danger:: Just this
   line
",
        rule: Rule::document,
        tokens: [
            admonition_gen(0, 28, [
                admonition_type(3, 7),
                paragraph(13, 27, [ str(13, 27) ]),
            ]),
            admonition(28, 73, [
                admonition_title(44, 57, [ str(44, 57) ]),
                paragraph(62, 71, [ str(62, 71) ]),
            ]),
            admonition_gen(73, 103, [
                admonition_type(76, 82),
                paragraph(85, 103, [ str(85, 94), ws_newline(94, 95), str(98, 102) ]),
            ]),
        ]
    };
}

#[test]
fn admonition_title_continued() {
    parses_to! {
        parser: RstParser,
        input: "\
.. admonition:: Long title
   continued here

   Body.
",
        rule: Rule::document,
        tokens: [
            admonition(0, 55, [
                admonition_title(16, 44, [ str(16, 26), ws_newline(26, 27), str(30, 44) ]),
                paragraph(49, 54, [ str(49, 54) ]),
            ]),
        ]
    };
}

#[test]
fn blockquote_no_attribution() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   Block quote.

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 29, [
                paragraph(15, 27, [ str(15, 27) ]),
            ]),
            paragraph(29, 39, [ str(29, 39) ]),
        ]
    };
}

#[test]
fn blockquote_small_indent() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

  Two spaces.

Paragraph.

 One space.

 Still quoted.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 27, [
                paragraph(14, 25, [ str(14, 25) ]),
            ]),
            paragraph(27, 37, [ str(27, 37) ]),
            block_quote(39, 67, [
                paragraph(40, 50, [ str(40, 50) ]),
                paragraph(53, 66, [ str(53, 66) ]),
            ]),
        ]
    };
}

#[test]
fn blockquote_fake_attribution() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   -- Not an attribution

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 38, [
                paragraph(15, 36, [ str(15, 36) ]),
            ]),
            paragraph(38, 48, [ str(38, 48) ]),
        ]
    };
}

#[test]
fn blockquote_simple() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   Block quote.

   -- Attribution

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 46, [
                paragraph(15, 27, [ str(15, 27) ]),
                attribution(32, 46, [ str(35, 46) ]),
            ]),
            paragraph(48, 58, [ str(48, 58) ]),
        ]
    };
}

#[test]
fn blockquote_multiline_attribution() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   Block quote.

   --Attribution line one
   and line two

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 71, [
                paragraph(15, 27, [ str(15, 27) ]),
                attribution(32, 71, [ str(34, 54), ws_newline(54, 55), str(58, 70) ]),
            ]),
            paragraph(72, 82, [ str(72, 82) ]),
        ]
    };
}

#[test]
fn blockquote_multiline_attribution_2() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   -- Invalid attribution

   Block quote.

   -- Attribution line one
      and line two

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 102, [
                paragraph(15, 37, [ str(15, 37) ]),
                paragraph(42, 54, [ str(42, 54) ]),
                attribution(59, 102, [ str(62, 82), ws_newline(82, 83), str(89, 101) ])
            ]),
            paragraph(103, 113, [ str(103, 113) ]),
        ]
    };
}

#[test]
fn blockquote_back_to_back() {
    parses_to! {
        parser: RstParser,
        input: "\
Paragraph.

   Block quote 1.

   -- Attribution 1

   Block quote 2.

   --Attribution 2

Paragraph.
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 10, [ str(0, 10) ]),
            block_quote(12, 50, [
                paragraph(15, 29, [ str(15, 29) ]),
                attribution(34, 50, [ str(37, 50) ]),
            ]),
            block_quote(52, 89, [
                paragraph(55, 69, [ str(55, 69) ]),
                attribution(74, 89, [ str(76, 89) ]),
            ]),
            paragraph(91, 101, [ str(91, 101) ]),
        ]
    };
}
#[test]

fn block_quote_directive() {
    parses_to! {
        parser: RstParser,
        input: "\
.. epigraph::

   Single line

The end
",
        rule: Rule::document,
        tokens: [
            block_quote_directive(0, 31, [
                block_quote_type(3, 11),
                paragraph(18, 29, [ str(18, 29) ]),
            ]),
            paragraph(31, 38, [ str(31, 38) ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn literal_block() {
    parses_to! {
        parser: RstParser,
        input: "\
::

   print('x')

   # second line

The end
",
        rule: Rule::document,
        tokens: [
            literal_block(0, 36, [
                literal_lines(7, 36, [
                    literal_line(7, 18),
                    literal_line_blank(18, 19),
                    literal_line(22, 36),
                ]),
            ]),
            paragraph(37, 44, [ str(37, 44) ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn code_directive() {
    parses_to! {
        parser: RstParser,
        input: "\
.. code::

   Single line

.. code-block:: python

   print('x')

   # second line

The end
",
        rule: Rule::document,
        tokens: [
            code_directive(0, 26, [
                literal_lines(14, 26, [ literal_line(14, 26) ]),
            ]),
            code_directive(27, 83, [
                source(43, 49),
                literal_lines(54, 83, [
                    literal_line(54, 65),
                    literal_line_blank(65, 66),
                    literal_line(69, 83),
                ]),
            ]),
            paragraph(84, 91, [ str(84, 91) ]),
        ]
    };
}

#[test]
fn code_directive_indentation() {
    parses_to! {
        parser: RstParser,
        input: "\
.. code:: python

  print('x')
",
        rule: Rule::document,
        tokens: [
            code_directive(0, 31, [
                source(10, 16),
                literal_lines(20, 31, [ literal_line(20, 31) ]),
            ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn raw() {
    parses_to! {
        parser: RstParser,
        input: "\
.. raw:: html

   hello <span>world</span>

.. raw:: html

   hello <pre>world

   parse</pre> this

The end
",
        rule: Rule::document,
        tokens: [
            raw_directive(0, 43, [
                raw_output_format(9, 13),
                raw_block(18, 43, [
                    raw_line(18, 43),
                ]),
            ]),
            raw_directive(44, 100, [
                raw_output_format(53, 57),
                raw_block(62, 100, [
                    raw_line(62, 79),
                    raw_line_blank(79, 80),
                    raw_line(83, 100),
                ]),
            ]),
            paragraph(101, 108, [ str(101, 108) ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn comments() {
    parses_to! {
        parser: RstParser,
        input: "\
.. This is a comment

..
   This as well.

..
   _so: is this!
..
   [and] this!
..
   this:: too!
..
   |even| this:: !
.. With a title..

   and a blank line...
   followed by a non-blank line

   and another one.
..
.. Comments can also be
   run-in like this
",
        rule: Rule::document,
        tokens: [
            block_comment(0, 22, [
                comment_line(3, 21),
            ]),
            block_comment(22, 43, [
                comment_line(28, 42),
            ]),
            block_comment(43, 63, [
                comment_line(49, 63),
            ]),
            block_comment(63, 81, [
                comment_line(69, 81),
            ]),
            block_comment(81, 99, [
                comment_line(87, 99),
            ]),
            block_comment(99, 121, [
                comment_line(105, 121),
            ]),
            block_comment(121, 216, [
                comment_line(124, 139),
                comment_line_blank(139, 140),
                comment_line(143, 163),
                comment_line(166, 195),
                comment_line_blank(195, 196),
                comment_line(199, 216),
            ]),
            block_comment(216, 219),
            block_comment(219, 263, [
                comment_line(222, 243),
                comment_line(246, 263),
            ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn substitutions() {
    parses_to! {
        parser: RstParser,
        input: "\
A |subst| in-line
a |wrapped
subst| too

.. |subst| replace:: substitution
.. |subst2| replace:: it can also
   be hanging
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 40, [
                str(0, 2),
                substitution_name(3, 8),
                str(9, 17), ws_newline(17, 18),
                str(18, 20),
                substitution_name(21, 34),
                str(35, 39),
            ]),
            substitution_def(41, 74, [
                substitution_name(45, 50),
                replace(52, 74, [ paragraph(62, 74, [str(62, 74)]) ]),
            ]),
            substitution_def(75, 123, [
                substitution_name(79, 85),
                replace(87, 123, [ paragraph(97, 123, [
                    str(97, 108), ws_newline(108, 109),
                    str(112, 122),
                ]) ]),
            ]),
        ]
    };
}

#[test]
fn substitution_in_literal() {
    parses_to! {
        parser: RstParser,
        input: "Just ``|code|``, really ``*code* |only|``",
        rule: Rule::document,
        tokens: [
            paragraph(0, 41, [
                str(0, 5),
                literal(7, 13),
                str(15, 24),
                literal(26, 39),
            ]),
        ]
    };
}

#[test]
fn no_substitution_in_grid_table() {
    parses_to! {
        parser: RstParser,
        input: "\
+---+
| a |
+---+
| b |
+---+
",
        rule: Rule::paragraph,
        tokens: [
            paragraph(0, 30, [
                str(0, 5), ws_newline(5, 6),
                str(6, 11), ws_newline(11, 12),
                str(12, 17), ws_newline(17, 18),
                str(18, 23), ws_newline(23, 24),
                str(24, 29),
            ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn substitution_image() {
    parses_to! {
        parser: RstParser,
        input: "\
.. |subst| image:: thing.png
   :target: foo.html
",
        rule: Rule::document,
        tokens: [
            substitution_def(0, 50, [
                substitution_name(4, 9),
                image(11, 50, [
                    line(18, 29, [ str(18, 28) ]),
                    image_option(32, 50, [
                        image_opt_name(33, 39),
                        image_opt_val(41, 49),
                    ]),
                ]),
            ]),
        ]
    };
}

#[allow(clippy::cognitive_complexity)]
#[test]
fn substitution_image_with_alt() {
    parses_to! {
        parser: RstParser,
        input: "\
.. |subst| image:: thing.png
   :alt: A thing
   :target: foo.html
",
        rule: Rule::document,
        tokens: [
            substitution_def(0, 67, [
                substitution_name(4, 9),
                image(11, 67, [
                    line(18, 29, [ str(18, 28) ]),
                    image_option(32, 46, [
                        image_opt_name(33, 36),
                        image_opt_val(38, 45),
                    ]),
                    image_option(49, 67, [
                        image_opt_name(50, 56),
                        image_opt_val(58, 66),
                    ]),
                ]),
            ]),
        ]
    };
}

// TODO: test images

#[allow(clippy::cognitive_complexity)]
#[test]
fn nested_lists() {
    parses_to! {
        parser: RstParser,
        input: "\
paragraph

-  item 1
-  item 2
   more text
   more text 2
   more text 3
   - nested item 1
   - nested item 2
   - nested item 3
",
        rule: Rule::document,
        tokens: [
            paragraph(0, 9, [ str(0, 9) ]),
            bullet_list(11, 131, [
                bullet_item(11, 21, [
                    paragraph(14, 20, [ str(14, 20) ]),
                ]),
                bullet_item(21, 131, [
                    paragraph(24, 74, [
                        str(24, 30), ws_newline(30, 31),
                        str(34, 43), ws_newline(43, 44),
                        str(47, 58), ws_newline(58, 59),
                        str(62, 73),
                    ]),
                    bullet_list(77, 131, [
                        bullet_item( 77,  93, [ paragraph( 79,  92, [str( 79,  92)]) ]),
                        bullet_item( 96, 112, [ paragraph( 98, 111, [str( 98, 111)]) ]),
                        bullet_item(115, 131, [ paragraph(117, 130, [str(117, 130)]) ]),
                    ]),
                ]),
            ]),
        ]
    }
}
