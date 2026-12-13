"""Check shared user-page text; use --self-test for Given/When/Then rejection tests."""


def self_test():
    """Given valid pages, when one rule breaks, then name the page and fault."""
    reference = "### rafter_length\n\n**In plain words:** Finds the cut length.\n\n**Inputs:** run\n"
    catalog = paragraphs(reference)
    page = LANGUAGES + "\n## Release notes\n" + reference + "\n" + FOOTER
    assert not check_page("sample.md", page, catalog)
    cases = [
        (page.replace(reference, ""), "missing function"),
        (page.replace("Finds the cut length.", "Changed words."), "plain words"),
        (page.replace(FOOTER, "<!-- user-page -->"), "footer"),
        (page.replace(LANGUAGES, ""), "Languages"),
        (page.replace("## Release notes", "## History"), "Release notes"),
        (page.replace(reference, "### rafter_length\n"), "plain words"),
    ]
    cases.extend((page + "\n" + text, "banned text") for text in BANNED)
    for broken, fault in cases:
        errors = check_page("sample.md", broken, catalog)
        assert any("sample.md" in error and fault in error for error in errors), errors
    assert not check_page("sample.md", page + "\n## Technical notes\nfixture", catalog)
    assert check_page("sample.md", page + "\n## Technical notes\nfixture\n## More", catalog)
    assert not check_page("sample.md", page.replace("rafter_length", "NewRafterLength"), catalog)
    assert not check_page("sample.md", page.replace("rafter_length", "rafterLength"), catalog)
    assert not check_page("sample.md", page.replace(reference, "Not in this language: rafter_length"), catalog)
    assert check_page("sample.md", page.replace(reference, "Not in this language: other"), catalog)
    assert check_catalog("functions.md", reference, {"rafter_length", "pitch_angle"})
    assert not check_page("sample.md", "unmarked page", catalog)
    print("check_pages self-test: OK")


if __name__ == "__main__":
    self_test()
