use pretty_assertions::assert_eq;

use rst_parser::parse;

use crate::html::render_html;

fn check_renders_to(rst: &str, expected: &str) {
    println!("Rendering:\n{rst}\n---");
    let doc = parse(rst).expect("Cannot parse");
    let mut result_data: Vec<u8> = vec![];
    render_html(&doc, &mut result_data, false).expect("Render error");
    let result = String::from_utf8(result_data).expect("Could not decode");
    assert_eq!(result.as_str().trim(), expected);
    println!("{expected}");
}

#[test]
fn simple_string() {
    check_renders_to("Simple String", "<p>Simple String</p>");
}

#[test]
fn simple_string_with_markup() {
    check_renders_to(
        "Simple String with *emph* and **strong**",
        "<p>Simple String with <em>emph</em> and <strong>strong</strong></p>",
    );
}

#[test]
fn inline_literal() {
    check_renders_to(
        "Simple String with an even simpler ``inline literal``",
        "<p>Simple String with an even simpler <code>inline literal</code></p>",
    );
}

/*
#[test]
fn test_reference_anonymous() {
    check_renders_to("\
A simple `anonymous reference`__

__ http://www.test.com/test_url
", "\
<p>A simple <a href=\"http://www.test.com/test_url\">anonymous reference</a></p>\
");
}
*/

#[test]
fn anonymous_embedded_uri() {
    check_renders_to(
        "`one <http://one.org/>`__, `<http://two.org/>`__, and `three <three_>`__.\n\n.. _three: http://three.org/\n",
        "<p><a href=\"http://one.org/\">one</a>, <a href=\"http://two.org/\">http://two.org/</a>, and <a href=\"http://three.org/\">three</a>.</p>",
    );
}

#[test]
fn two_paragraphs() {
    check_renders_to(
        "One paragraph.\n\nTwo paragraphs.",
        "<p>One paragraph.</p>\n<p>Two paragraphs.</p>",
    );
}

#[test]
fn named_reference() {
    check_renders_to(
        "\
A simple `named reference`_ with stuff in between the
reference and the target.

.. _`named reference`: http://www.test.com/test_url
",
        "\
<p>A simple <a href=\"http://www.test.com/test_url\">named reference</a> with stuff in between the \
reference and the target.</p>\
",
    );
}

#[test]
fn reference_name_normalization() {
    check_renders_to(
        "Foo_, `foo  BAR`_, and `foo\nbar`_\n\n.. _foo: http://foo.org/\n.. _Foo Bar: http://foobar.org/\n",
        "<p><a href=\"http://foo.org/\">Foo</a>, <a href=\"http://foobar.org/\">foo  BAR</a>, and <a href=\"http://foobar.org/\">foo\nbar</a></p>",
    );
}

#[test]
fn standalone_hyperlinks() {
    check_renders_to(
        "\
Some http://url and a not_url_scheme:foo that is not supposed to be an url.
",
        "\
<p>Some <a href=\"http://url/\">http://url</a> and a not_url_scheme:foo that is not supposed to be an url.</p>\
",
    );
}

#[test]
fn substitution() {
    check_renders_to(
        "\
A |subst|, and a |wrapped
subst|.

.. |subst| replace:: text substitution
.. |wrapped subst| replace:: wrapped one
",
        "<p>A text substitution, and a wrapped one.</p>",
    );
}

#[test]
fn undefined_substitution() {
    check_renders_to(
        "An |undefined| substitution.",
        "<p>An <span class=\"problematic\">|undefined|</span> substitution.</p>",
    );
}

#[test]
fn not_substitution_literal() {
    check_renders_to(
        "\
hello ``foo.map(|world| world + 42)``

.. |world| replace:: something different

.. code::

   foo.map(|world| world + 42)

::

    hay! |x|
",
        "<p>hello <code>foo.map(|world| world + 42)</code></p>
<pre><code>foo.map(|world| world + 42)\n</code></pre>
<pre>hay! |x|\n</pre>",
    );
}

#[test]
fn auto_numbered_footnotes() {
    check_renders_to(
        "[#]_ [#]_ [#]_\n\n.. [#] One\n.. [#] Two\n.. [#] Three\n",
        "<p><sup id=\"footnote-reference-1\" class=\"footnote-reference\"><a href=\"#footnote-1\">[1]</a></sup> <sup id=\"footnote-reference-2\" class=\"footnote-reference\"><a href=\"#footnote-2\">[2]</a></sup> <sup id=\"footnote-reference-3\" class=\"footnote-reference\"><a href=\"#footnote-3\">[3]</a></sup></p>\n<ol class=\"footnotes\">\n<li id=\"footnote-1\" value=\"1\"><span class=\"backrefs\">(<a href=\"#footnote-reference-1\">1</a>)&nbsp;</span><p>One</p></li>\n<li id=\"footnote-2\" value=\"2\"><span class=\"backrefs\">(<a href=\"#footnote-reference-2\">1</a>)&nbsp;</span><p>Two</p></li>\n<li id=\"footnote-3\" value=\"3\"><span class=\"backrefs\">(<a href=\"#footnote-reference-3\">1</a>)&nbsp;</span><p>Three</p></li>\n</ol>",
    );
    check_renders_to(
        "[1]_ [#]_\n\n.. [1] One\n.. [#] Two\n",
        "<p><sup id=\"footnote-reference-1\" class=\"footnote-reference\"><a href=\"#footnote-1\">[1]</a></sup> <sup id=\"footnote-reference-2\" class=\"footnote-reference\"><a href=\"#footnote-2\">[2]</a></sup></p>\n<ol class=\"footnotes\">\n<li id=\"footnote-1\" value=\"1\"><span class=\"backrefs\">(<a href=\"#footnote-reference-1\">1</a>)&nbsp;</span><p>One</p></li>\n<li id=\"footnote-2\" value=\"2\"><span class=\"backrefs\">(<a href=\"#footnote-reference-2\">1</a>)&nbsp;</span><p>Two</p></li>\n</ol>",
    );
}

#[test]
fn footnote() {
    // TODO: reference resolution
    // TODO: auto-numbering over separate blocks
    check_renders_to(
        "\
Footnotes 1: [#]_, 3: [#]_, 33: [33]_, \\*: [*]_, 2: [#named]_, 4: [#]_.

.. [#] Footnote *1*
.. [33] Footnote *33*
   More
.. [#named] Footnote *2*
.. [#] Footnote *3*
.. [*] Symbol
.. [#] Footnote *4*
",
        "\
<p>Footnotes \
1: <sup id=\"footnote-reference-1\" class=\"footnote-reference\"><a href=\"#footnote-1\">[1]</a></sup>, \
3: <sup id=\"footnote-reference-2\" class=\"footnote-reference\"><a href=\"#footnote-3\">[3]</a></sup>, \
33: <sup id=\"footnote-reference-3\" class=\"footnote-reference\"><a href=\"#footnote-2\">[33]</a></sup>, \
*: <sup id=\"footnote-reference-4\" class=\"footnote-reference\"><a href=\"#footnote-4\" class=\"symbol\"><data value=\"1\">*</data></a></sup>, \
2: <sup id=\"footnote-reference-5\" class=\"footnote-reference\"><a href=\"#named\">[2]</a></sup>, \
4: <sup id=\"footnote-reference-6\" class=\"footnote-reference\"><a href=\"#footnote-5\">[4]</a></sup>.</p>
<ol class=\"footnotes\">
<li id=\"footnote-1\" value=\"1\"><span class=\"backrefs\">(<a href=\"#footnote-reference-1\">1</a>)&nbsp;</span><p>Footnote <em>1</em></p></li>
<li id=\"footnote-2\" value=\"33\"><span class=\"backrefs\">(<a href=\"#footnote-reference-3\">1</a>)&nbsp;</span><p>Footnote <em>33</em> More</p></li>
<li id=\"named\" value=\"2\"><span class=\"backrefs\">(<a href=\"#footnote-reference-5\">1</a>)&nbsp;</span><p>Footnote <em>2</em></p></li>
<li id=\"footnote-3\" value=\"3\"><span class=\"backrefs\">(<a href=\"#footnote-reference-2\">1</a>)&nbsp;</span><p>Footnote <em>3</em></p></li>
<li id=\"footnote-4\" value=\"1\" class=\"symbol\"><span class=\"backrefs\">(<a href=\"#footnote-reference-4\">1</a>)&nbsp;</span><p>Symbol</p></li>
<li id=\"footnote-5\" value=\"4\"><span class=\"backrefs\">(<a href=\"#footnote-reference-6\">1</a>)&nbsp;</span><p>Footnote <em>4</em></p></li>
</ol>\
",
    );
}

/*
#[test]
fn test_section_hierarchy() {
    check_renders_to("\
+++++
Title
+++++

Subtitle
========

Some stuff

Section
-------

Some more stuff

Another Section
...............

And even more stuff
", "\
<p>Some stuff</p>
<section id=\"section\">
<h1>Section</h1>
<p>Some more stuff</p>
<section id=\"another-section\">
<h2>Another Section</h2>
<p>And even more stuff</p>
</section>
</section>\
");
}

#[test]
fn test_docinfo_title() {
    check_renders_to("\
+++++
Title
+++++

:author: me

Some stuff
", "\
<main id=\"title\">
<h1 class=\"title\">Title</h1>
<dl class=\"docinfo simple\">
<dt class=\"author\">Author</dt>
<dd class=\"author\"><p>me</p></dd>
</dl>
<p>Some stuff</p>
</main>\
");
}
*/

#[test]
fn section_hierarchy() {
    check_renders_to(
        "\
+++++
Title
+++++

Not A Subtitle
==============

Some stuff

Section
-------

Some more stuff

Another Section
...............

And even more stuff
",
        "\
<section id=\"title\">
<h1>Title</h1>
<section id=\"not-a-subtitle\">
<h2>Not A Subtitle</h2>
<p>Some stuff</p>
<section id=\"section\">
<h3>Section</h3>
<p>Some more stuff</p>
<section id=\"another-section\">
<h4>Another Section</h4>
<p>And even more stuff</p>
</section>
</section>
</section>
</section>\
",
    );
}

#[test]
fn many_sections() {
    check_renders_to(
        "\
+++++++++
heading 1
+++++++++

heading 2
=========

First stuff

heading 2a
----------

First detail

heading 3
=========

Second stuff

heading 3a
----------

Second detail
",
        "\
<section id=\"heading-1\">
<h1>heading 1</h1>
<section id=\"heading-2\">
<h2>heading 2</h2>
<p>First stuff</p>
<section id=\"heading-2a\">
<h3>heading 2a</h3>
<p>First detail</p>
</section>
</section>
<section id=\"heading-3\">
<h2>heading 3</h2>
<p>Second stuff</p>
<section id=\"heading-3a\">
<h3>heading 3a</h3>
<p>Second detail</p>
</section>
</section>
</section>\
",
    );
}

#[test]
fn named_footnote_references() {
    check_renders_to(
        "[#B]_ [#a]_\n\n.. [33] Other\n.. [#A] A\n.. [#b] B\n",
        "<p><sup id=\"footnote-reference-1\" class=\"footnote-reference\"><a href=\"#b\">[2]</a></sup> <sup id=\"footnote-reference-2\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup></p>\n<ol class=\"footnotes\">\n<li id=\"footnote-1\" value=\"33\"><span class=\"backrefs\">()&nbsp;</span><p>Other</p></li>\n<li id=\"a\" value=\"1\"><span class=\"backrefs\">(<a href=\"#footnote-reference-2\">1</a>)&nbsp;</span><p>A</p></li>\n<li id=\"b\" value=\"2\"><span class=\"backrefs\">(<a href=\"#footnote-reference-1\">1</a>)&nbsp;</span><p>B</p></li>\n</ol>",
    );
}

#[test]
fn repeated_footnote_reference() {
    check_renders_to(
        "[#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_ [#a]_\n\n.. [#a] A\n",
        "<p><sup id=\"footnote-reference-1\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-2\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-3\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-4\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-5\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-6\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-7\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-8\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-9\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-10\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup> <sup id=\"footnote-reference-11\" class=\"footnote-reference\"><a href=\"#a\">[1]</a></sup></p>\n<ol class=\"footnotes\">\n<li id=\"a\" value=\"1\"><span class=\"backrefs\">(<a href=\"#footnote-reference-1\">1</a><a href=\"#footnote-reference-2\">2</a><a href=\"#footnote-reference-3\">3</a><a href=\"#footnote-reference-4\">4</a><a href=\"#footnote-reference-5\">5</a><a href=\"#footnote-reference-6\">6</a><a href=\"#footnote-reference-7\">7</a><a href=\"#footnote-reference-8\">8</a><a href=\"#footnote-reference-9\">9</a><a href=\"#footnote-reference-10\">10</a><a href=\"#footnote-reference-11\">11</a>)&nbsp;</span><p>A</p></li>\n</ol>",
    );
}

#[test]
fn undefined_footnote_references() {
    check_renders_to(
        "[1]_ [#]_ [#a]_ [*]_",
        "<p><span class=\"problematic\">[1]_</span> <span class=\"problematic\">[#]_</span> <span class=\"problematic\">[#a]_</span> <span class=\"problematic\">[*]_</span></p>",
    );
}

#[test]
fn bullet_list() {
    check_renders_to(
        "\
* bullet
* list
",
        "\
<ul>
<li><p>bullet</p></li>
<li><p>list</p></li>
</ul>\
",
    );
}

#[test]
fn block_quote_attribution() {
    check_renders_to(
        "\
Para.

   Quoted text.

   -- Name,
      *Book*
",
        "\
<p>Para.</p>
<blockquote><p>Quoted text.</p><cite>Name, <em>Book</em></cite></blockquote>\
",
    );
}

#[test]
fn admonition_nested() {
    check_renders_to(
        "\
.. note:: *outer*

    .. warning::

     inner, 1-space relative indent

    outer para

    .. admonition:: Some *Title*

        generic

after
",
        "\
<aside class=\"admonition note\"><p class=\"admonition-title\">Note!</p>
<p><em>outer</em></p>
<aside class=\"admonition warning\"><p class=\"admonition-title\">Warning!</p><p>inner, 1-space relative indent</p></aside>
<p>outer para</p>
<aside class=\"admonition admonition-some-title\"><p class=\"admonition-title\">Some <em>Title</em></p><p>generic</p></aside>
</aside>
<p>after</p>\
",
    );
}

#[test]
fn admonition_title_continued() {
    check_renders_to(
        "\
.. admonition:: Long title
   continued here

   Body.
",
        "<aside class=\"admonition admonition-long-title-continued-here\"><p class=\"admonition-title\">Long title continued here</p><p>Body.</p></aside>",
    );
}

/*
#[test]
fn test_table() {
    check_renders_to("\
.. table::
   :align: right

   +-----+-----+
   |  1  |  2  |
   +-----+-----+
   |  3  |  4  |
   +-----+-----+
", "\
<table class=\"align-right\">
<colgroup>
<col style=\"width: 50%%\" />
<col style=\"width: 50%%\" />
</colgroup>
<tbody>
<tr><td><p>1</p></td>
<td><p>2</p></td>
</tr>
<tr><td><p>3</p></td>
<td><p>4</p></td>
</tr>
</tbody>
</table>\
");
}
*/

#[test]
fn code() {
    check_renders_to(
        "\
.. code:: python

   def foo():
       print('Hi!')

       # comment
",
        "\
<pre><code class=\"language-python\">def foo():
    print('Hi!')

    # comment
</code></pre>\
",
    );
}

#[test]
fn raw_html() {
    check_renders_to(
        "\
.. raw:: html

   hello <span>world</span>
   <p>paragraph

   paragraph</p>

after

.. raw:: something_else

   into a black hole this goes
",
        "\
hello <span>world</span>
<p>paragraph

paragraph</p>

<p>after</p>\
",
    );
}

#[test]
fn comments() {
    check_renders_to(
        "\
.. Run-in
   comment

..

    block-like

    with blank lines
",
        "\
<!--Run-in
comment
-->
<!--block-like

with blank lines
-->\
",
    );
}

/*
#[test]
fn test_field_list() {
    check_renders_to("\
Not a docinfo.

:This: .. _target:

       is
:a:
:simple:
:field: list
", "\
<p>Not a docinfo.</p>
<dl class=\"field-list\">
<dt>This</dt>
<dd><p id=\"target\">is</p>
</dd>
<dt>a</dt>
<dd><p></p></dd>
<dt>simple</dt>
<dd><p></p></dd>
<dt>field</dt>
<dd><p>list</p>
</dd>
</dl>\
");
}
*/

/*
#[test]
fn test_field_list_long() {
    check_renders_to("\
Not a docinfo.

:This is: a
:simple field list with loooong field: names
", "\
<p>Not a docinfo.</p>
<dl class=\"field-list\">
<dt>This is</dt>
<dd><p>a</p>
</dd>
<dt>simple field list with loooong field</dt>
<dd><p>names</p>
</dd>
</dl>\
");
}
*/
