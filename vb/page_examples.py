"""Write each Visual Basic example of vb/README.md and its output under a folder.

Usage: python3 -I vb/page_examples.py <page> <folder> <assembly project>
Each example is a vb block that is followed by "Its output:" and a text block.
The folder gets ExampleN/Program.vb, ExampleN/ExampleN.vbproj and ExampleN.out.
"""
import re
import sys
from pathlib import Path

PROJECT = """<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <OptionStrict>On</OptionStrict>
    <OptionExplicit>On</OptionExplicit>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <UseAppHost>false</UseAppHost>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="{assembly}" />
  </ItemGroup>
</Project>
"""
PATTERN = re.compile(r"```vb\n(.*?)```\n\n(?:[^\n]*\n)*?Its output:\n\n```text\n(.*?)```", re.DOTALL)


def main() -> int:
    page, folder, assembly = (Path(arg).resolve() for arg in sys.argv[1:4])
    found = PATTERN.findall(page.read_text())
    if not found:
        sys.exit("the page has no example")
    for number, (code, output) in enumerate(found, 1):
        name = f"Example{number}"
        target = folder / name
        target.mkdir(parents=True, exist_ok=True)
        (target / "Program.vb").write_text(code)
        (target / f"{name}.vbproj").write_text(PROJECT.format(assembly=assembly))
        (folder / f"{name}.out").write_text(output)
    print(len(found))
    return 0


if __name__ == "__main__":
    sys.exit(main())
