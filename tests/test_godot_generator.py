from pathlib import Path
import sys

import pytest

from py2rust.godot import NATIVE_FILES, GodotGenerationError, GodotProject, generate_project
from py2rust.godot.__main__ import main


def test_generates_ten_consolidated_modules_and_is_idempotent(tmp_path: Path) -> None:
    tmp_path.joinpath("project.godot").write_text("config_version=5\n")
    project = GodotProject(tmp_path)
    generated = generate_project(project)
    native = tmp_path / "native"
    assert sorted(path.name for path in native.glob("*.rs")) == sorted([*NATIVE_FILES, "lib.rs"])
    assert len(generated) == 14
    assert 'crate-type = ["cdylib", "rlib"]' in (native / "Cargo.toml").read_text()
    assert 'godot = { version = "=0.2.4"' in (native / "Cargo.toml").read_text()
    assert "unsafe impl ExtensionLibrary" in (native / "lib.rs").read_text()
    assert "PythonGame" in (tmp_path / "native-modules.toml").read_text()
    extension = next(native.glob("*.gdextension")).read_text()
    assert 'linux.debug.x86_64 = "res://native/target/release/libopenciv3_native.so"' in extension
    generate_project(project, check=True)


def test_check_reports_differences_without_rewriting(tmp_path: Path) -> None:
    tmp_path.joinpath("project.godot").write_text("config_version=5\n")
    project = GodotProject(tmp_path)
    generate_project(project)
    modified = tmp_path / "native" / "game_node.rs"
    modified.write_text("changed\n")
    with pytest.raises(GodotGenerationError, match="game_node.rs"):
        generate_project(project, check=True)
    assert modified.read_text() == "changed\n"


def test_requires_a_godot_project(tmp_path: Path) -> None:
    with pytest.raises(GodotGenerationError, match="Not a Godot project"):
        generate_project(GodotProject(tmp_path))


def test_output_directory_keeps_the_source_project_intact(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    source = tmp_path / "source"
    source.mkdir()
    source.joinpath("project.godot").write_text("config_version=5\n")
    output = tmp_path / "staged"
    project = GodotProject(source)

    monkeypatch.setattr(sys, "argv", ["py2rust.godot", str(source), "--output", str(output)])
    assert main() == 0

    assert not (source / "native").exists()
    assert not (source / "native-modules.toml").exists()
    assert (output / "native" / "Cargo.toml").is_file()
    assert (output / "native-modules.toml").is_file()
    generate_project(project, destination=output, check=True)


def test_generates_from_source_when_project_file_is_in_staged_directory(tmp_path: Path) -> None:
    source = tmp_path / "source"
    source.mkdir()
    output = tmp_path / "staged"
    output.mkdir()
    output.joinpath("project.godot").write_text("config_version=5\n")

    generate_project(GodotProject(source), destination=output)

    assert not (source / "native").exists()
    assert (output / "native" / "openciv3.gdextension").is_file()
    generate_project(GodotProject(source), destination=output, check=True)


def test_generates_in_place_from_source_with_a_shared_project_template(tmp_path: Path) -> None:
    template = tmp_path / "native_standalone"
    template.mkdir()
    template.joinpath("project.godot").write_text("config_version=5\n")

    generate_project(GodotProject(tmp_path))

    assert not (tmp_path / "project.godot").exists()
    assert (tmp_path / "native" / "openciv3.gdextension").is_file()
