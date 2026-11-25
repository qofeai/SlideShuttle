import os
import json
import stat
import sys
import tempfile
import types
import unittest
from unittest.mock import patch
import zipfile
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parent))
sys.path.insert(0,str(Path(__file__).resolve().parent.parent / "skills/slideshuttle/scripts"))
import build as skill_build
from evaluate_pilot import extract_deck,normal,potential_overlaps,quoted_requirements
from render_and_score import structure


class HarnessTests(unittest.TestCase):
    def test_failed_build_with_a_delivery_is_never_deleted_on_retry(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            (out / 'deliverables').mkdir()
            artifact = out / 'deliverables/presentation.qppt'
            artifact.write_bytes(b'preserve the completed package')
            (out / 'build.json').write_text(json.dumps({'status': 'failed'}))
            with self.assertRaises(ValueError):
                skill_build.prepare_out_dir(out)
            self.assertEqual(artifact.read_bytes(), b'preserve the completed package')

    def test_incomplete_generation_is_not_a_success(self):
        with self.assertRaises(ValueError):extract_deck("<Deck><Slide/>")
        self.assertEqual(extract_deck('```xml\n<Deck><Slide/></Deck>\n```'),"<Deck><Slide/></Deck>")

    def test_content_check_normalizes_typography_but_does_not_invent_paraphrase_credit(self):
        self.assertEqual(normal("Airbnb’s 2021\nrelease."),normal("AIRBNB'S 2021 release"))
        self.assertNotEqual(normal("Release 100 upgrades"),normal("Many improvements released"))
        self.assertEqual(quoted_requirements('Title "References" and repeat "References", then “Branding”'),["References","Branding"])

    def test_background_boxes_are_not_text_overlap_failures(self):
        a={"id":"text","lineCount":1,"rect":{"x":0,"y":0,"width":100,"height":30}}
        bg={"id":"background","lineCount":None,"rect":{"x":0,"y":0,"width":100,"height":30}}
        self.assertEqual(potential_overlaps([a,bg]),[])
        b={**a,"id":"other"};self.assertEqual(len(potential_overlaps([a,b])),1)

    def test_blank_master_and_chart_do_not_get_l4_credit(self):
        with tempfile.TemporaryDirectory()as directory:
            path=Path(directory)/"fixture.pptx"
            with zipfile.ZipFile(path,"w")as z:
                z.writestr("ppt/slideMasters/slideMaster1.xml",'<p:sldMaster xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:nvGrpSpPr/><p:grpSpPr/></p:spTree></p:cSld></p:sldMaster>')
                z.writestr("ppt/charts/chart1.xml","<chart/>")
                z.writestr("ppt/embeddings/chart1.xlsx",b"fixture")
            result=structure(path)
            self.assertEqual(result["masters"],1)
            self.assertEqual(result["nativeCharts"],1)
            self.assertEqual(result["peiUpperBound"],2)
            self.assertFalse(result["peiL3MasterInheritanceVerified"])

    def test_build_discovers_cli_and_fonts_without_repo(self):
        with tempfile.TemporaryDirectory() as directory:
            prefix = Path(directory) / "prefix"
            (prefix / "bin").mkdir(parents=True)
            (prefix / "share/fonts").mkdir(parents=True)
            cli = prefix / "bin/slide-shuttle"
            cli.write_bytes(b"binary")
            cli.chmod(cli.stat().st_mode | stat.S_IXUSR)
            for weight in ["Regular", "Bold"]:
                (prefix / f"share/fonts/NotoSansCJK-{weight}.ttc").write_bytes(b"font")
            args = types.SimpleNamespace(repo=None, cli=None, font=[], doctor=True, source=None)
            fake_proc = types.SimpleNamespace(stdout="slide-shuttle 0.3.0\n", returncode=0)
            with patch.object(skill_build, "repository", return_value=None), patch.object(
                skill_build.shutil, "which", return_value=str(cli)
            ), patch.object(skill_build.subprocess, "run", return_value=fake_proc):
                info = skill_build.runtime(args)
            self.assertEqual(info["cli"], str(cli.resolve()))
            self.assertEqual(
                info["fonts"],
                [
                    str((prefix / "share/fonts/NotoSansCJK-Regular.ttc").resolve()),
                    str((prefix / "share/fonts/NotoSansCJK-Bold.ttc").resolve()),
                ],
            )

    def test_motion_restraint_audit_flags_unrequested_and_flashy_animations(self):
        from visual_audit import audit_visual
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "pages").mkdir()
            (root / "deck.xml").write_text(
                '<Deck width="1280px" height="720px" font-family="Noto Sans CJK SC" transition="zoom">'
                '<Slide src="pages/01.xml"/></Deck>',
                encoding="utf-8",
            )
            (root / "pages/01.xml").write_text(
                '<Slide id="s1" background="#FFFFFF">'
                '<Text id="title" style="font-size:40px;line-height:52px;color:#111111">Claim</Text>'
                '<Animate target="title" effect="fly-in"/>'
                '</Slide>',
                encoding="utf-8",
            )
            check = {"pages": [{"id": "s1", "nodes": [{"id": "title", "lineCount": 1, "rect": {"x": 64, "y": 56, "width": 300, "height": 52}}]}]}
            warnings, _, _ = audit_visual(root / "deck.xml", check, allow_motion=False)
            codes = {w["code"] for w in warnings}
            self.assertIn("flashy_transition", codes)
            self.assertIn("unrequested_animation", codes)
            self.assertIn("flashy_animation", codes)
            # With --allow-motion and subtle appear, animation warnings clear
            (root / "deck.xml").write_text(
                '<Deck width="1280px" height="720px" font-family="Noto Sans CJK SC">'
                '<Slide src="pages/01.xml"/></Deck>',
                encoding="utf-8",
            )
            (root / "pages/01.xml").write_text(
                '<Slide id="s1" background="#FFFFFF">'
                '<Text id="title" style="font-size:40px;line-height:52px;color:#111111">Claim</Text>'
                '<Animate target="title" effect="appear"/>'
                '</Slide>',
                encoding="utf-8",
            )
            warnings_ok, _, _ = audit_visual(root / "deck.xml", check, allow_motion=True)
            self.assertEqual([w for w in warnings_ok if "animation" in w["code"] or "transition" in w["code"]], [])

    def test_media_add_and_inspect_local_png(self):
        import media as skill_media
        with tempfile.TemporaryDirectory() as directory:
            out_dir = Path(directory) / "media"
            # Reuse a real PNG fixture in the repo
            src_png = Path(__file__).resolve().parent.parent / "examples/palette.png"
            info = skill_media.cmd_add(types.SimpleNamespace(source=src_png, out=out_dir, name="sample"))
            self.assertEqual(info["count"], 1)
            asset = info["assets"][0]
            self.assertEqual(asset["format"], "png")
            self.assertGreater(asset["width"], 0)
            self.assertEqual(asset["relativeSrc"], "media/sample.png")
            inspected = skill_media.cmd_inspect(types.SimpleNamespace(dir=out_dir))
            self.assertEqual(inspected["count"], 1)
            self.assertTrue(inspected["assets"][0]["valid"])


if __name__=="__main__":unittest.main()
