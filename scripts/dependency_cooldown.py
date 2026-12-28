#!/usr/bin/env python3
"""Bound registry-age decisions before existing graph/source publication.

This module supplies no source, licence, provider or build-script approval.
The existing code-owned dependency policy remains the acceptance owner. Cargo
retains locked versions and permits missing publication times; this additional
admission rejects incomplete changed-graph evidence rather than calling either
case an age pass. The exact pre-policy baseline is grandfathered once.
"""
from __future__ import annotations

import argparse
from datetime import datetime, timedelta, timezone
from functools import lru_cache
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import tempfile
import tomllib
from types import ModuleType
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
BASELINE_LOCK = "2ccabde33a800b745c42b4fe96dc4a6c300b1961ac87e149d313cae41fde5f2e"
BASELINE_REGISTRY = "622bd793fc19f6edea04a104463028739ec80a842da17a04981ff5b7d15e68b7"
POLICY = {"minimum_age": "14 days", "incompatible_publish_age": "deny"}
# One fixed, local-only CNG successor on the resolved root KE/Core graph.
CNG_WORKSPACE: Path = Path("tools/crypto-cng-lifecycle")
CNG_LOCK: str = (CNG_WORKSPACE / "Cargo.lock").as_posix()
CNG_MANIFEST: str = (CNG_WORKSPACE / "Cargo.toml").as_posix()
CNG_INPUT_OWNER: str = "scripts/refresh-product-advisories.py"
# Historical standalone predecessor, retained separately from its current owner.
CNG_BASELINE_INPUTS: dict[str, str] = {
    "Cargo.lock": "9969ca7781fb872cfcf824435ebf349a084186267ca4ae8de96896ae066a97a3",
    "Cargo.toml": "e2eb4dfa6a2417dbf06d626a3dd9ec69a52e3e92154b0cc200b35d46d51a8f15",
    "deny.toml": "ec80998d7d8ec4a9c572a2b4511317a036371cc1d604c1bd59660de187a87db6",
}
CNG_BASELINE_REGISTRY: str = "8d8eddaa26bfb2800399527310019571d468744fa97cd610b2541727c48a522f"
CNG_PROPOSED_LOCK: str = "ae30b8989e6b8bf1746029d63aff5e443cad5bad107f915e4d36fb19150fab5b"
CNG_PROPOSED_GRAPH: str = "a132a1cdc34b5b46e89b3493cc85b4554efeafc6e034f157edd69ffb2fa47515"
CNG_ROOT_MANIFESTS: str = "26d28028f2fd96eeab578505df403671bba31213fbe43b28559d8df89fda8582"
CNG_ROOT_CONFIGURATION: str = "0f56f93b35b5d85a490afe3d62f53511f5697465b0d18564ffee805b761232a5"
CNG_ROOT_LOCK: str = "b367cabc9d27677ec58c4bdb39c1113a19cce4b7feabfd6c0463b830924aff9c"
# Ordinary peer successor on the accepted local Core-edge baseline.
NTS_KE_PEER_BASELINE_INPUTS: dict[str, str] = {**CNG_BASELINE_INPUTS, "Cargo.lock": CNG_PROPOSED_LOCK}
# C218/C220 reviewed only this ordinary standalone dependency change.
# The accepted input triple remains owned by refresh-product-advisories.py.
NTS_KE_PEER_PROPOSAL: str = "c3b5c02e058a38b348502731f6e2bb60b7426e2e6bd9e1c6740adb8c45d5614a"
NTS_KE_PEER_GRAPH: str = "d4a0ee4fc41a58bd16ad685b25fda7ca656bcd5731f4dd943afb2afa15511cd0"
NTS_KE_PEER_REGISTRY: str = "8afa9e11d37d39b6cf52fcc1ca3046c710a7e6825887de5077f44d4b2c479fb4"
NTS_KE_PEER_REMOVED: tuple[str, str, str, str] = (
    "pin-project-lite", "0.2.17", REGISTRY,
    "a89322df9ebe1c1578d689c92318e070967d1042b512afbe49518723f4e6d5cd",
)
NTS_KE_PEER_ADDED: tuple[str, str, str, str] = (
    "pin-project-lite", "0.2.19", REGISTRY,
    "f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe",
)
SERVICE_FIXTURE_MANIFEST: str = "tools/windows-service-fixture/Cargo.toml"
SERVICE_FIXTURE_LOCK: str = "tools/windows-service-fixture/Cargo.lock"
SERVICE_FIXTURE_BASELINE_LOCK: str = "7946166bf913eabec7b2534d82253a919154c895af9e01e32d8b78a2f70d92fd"
SERVICE_FIXTURE_BASELINE_REGISTRY: str = "c923d4de22058e3da1f0e2d2d3f530958a12d6e51ab60774296e410be68d88a7"
SERVICE_FIXTURE_EXCEPTION: str = "OD-04-PIN-PROJECT-LITE-FIXTURE-20261202"
SERVICE_FIXTURE_PPL_LOCK: str = "df0208f2f64fa7c8fb47ed25982fabd144da6a7f08092f75914bdcbf9f323bcb"
SERVICE_FIXTURE_PPL_REGISTRY: str = "3e6c156e8b6a01d058113290cb12a3e6b57400c30f8ae60a7ac62f369ff4a465"
# Canonical hash of the admitted PPL resolution whose emitted lock is above.
SERVICE_FIXTURE_PPL_RESOLUTION: str = "f0db356a1c3a660f48d765581d945f90e688631dc5a2215b7b7947fe1357f8dd"
SERVICE_FIXTURE_SERDE_JSON_EXCEPTION: str = "OD-04-SERDE-JSON-FIXTURE-20261208"
SERVICE_FIXTURE_SERDE_JSON_BASELINE_MANIFEST: str = "dfefc98e518812300628a660a4ce2428248804460126f979107ba300a04b9873"
SERVICE_FIXTURE_SERDE_JSON_MANIFEST: str = "f95e500b3943daf6cd38fb52956e17611384068e2119db9b68dc16d039425b02"
SERVICE_FIXTURE_SERDE_JSON_LOCK: str = "b7f6676826bcf0e0460012b0b218faf9644e8926a1a69502bbd1621266ff4181"
SERVICE_FIXTURE_SERDE_JSON_REGISTRY: str = "027eb74b93ba1f4d9314589cd4f1604c16a4aff0c461b11360d2aefc8e9cfcc2"
SERVICE_FIXTURE_SERDE_JSON_RESOLUTION: str = "5bb73f2ad91e8834d44a14f3a1bdb062038008c36be5359038da23cbd9942e7f"
SERVICE_FIXTURE_ENGINE_MANIFEST: str = "af58fa07f0fb7f0de4d43924746909bf2ee1151a5375c0c6979f35eacdda974b"
SERVICE_FIXTURE_ENGINE_LOCK: str = "40fec329d088eca7443fd6b261c64c63e5978b2dd1a3ab106057dbe88ee7478b"
SERVICE_FIXTURE_ENGINE_REGISTRY: str = "192cdb9893528e3fda7b75ead566632a8ed5a1f86be06dce016fa94a43345ead"
SERVICE_FIXTURE_ENGINE_RESOLUTION: str = "73ae412f19deb9a28cc54dcabf2000e00c86c1b6cf18acf101484f50a9f45c9c"
# Ordinary local-only Core settlement successor, with the Engine baseline retained.
SERVICE_FIXTURE_CURRENT_MANIFEST: str = "c69e78d5558da67894c15b8a0f0848e72c4d008e37a0158b47c96987d3934fea"
SERVICE_FIXTURE_CURRENT_LOCK: str = "706e8712869e0c49dd03dacd2e3b6647625e0e2d113423e9fb7d32265ac973ac"
SERVICE_FIXTURE_CURRENT_REGISTRY: str = SERVICE_FIXTURE_ENGINE_REGISTRY
SERVICE_FIXTURE_CORE_RESOLUTION: str = "ede9757b066959b370af4d7d3257a460af2a824074a4c71b113e207c7eaff86f"
SERVICE_FIXTURE_CURRENT_RESOLUTION: str = SERVICE_FIXTURE_CORE_RESOLUTION
ROOT_RESOLUTION_BEFORE_FIXTURE_SERDE_JSON: str = "759d9481646b5384804c5ac3c241852b88144f5297a9f9c818b8efa5b5942e10"
SERDE_JSON_EXCEPTION: str = "OD-04-SERDE-JSON-20261207"
SERDE_JSON_MANIFEST: str = "crates/nevrotick-ui/Cargo.toml"
# The same lock occurs in two accepted contexts. Only the later root
# admission (including the independent fixture's Core edge) was approved.
FIELD_OFFSET_EXCEPTION: str = "OD-04-FIELD-OFFSET-20261228"
FIELD_OFFSET_BASELINE: str = "0389083f5dce0d0bc418cec229329d6d6de2c1625895e28f57f807e3907df589"
FIELD_OFFSET_MANIFESTS: str = "a908205ed17d4ebaadcde9e4d56f0d29e54e36b841139b2ec656a908e3d64cb4"
FIELD_OFFSET_PROPOSAL: str = "272a03ec72ba2c3a0013025629d13d8c4e70513b6c48a38e9e537345d1b85b69"
FIELD_OFFSET_GRAPH: str = "5b7e3190cf0b5823a3f6427ebcf227e9b654b4b6ac3d6a6d843f35818ba597ec"
FIELD_OFFSET_INDEX: str = "02c1fcd99c046e7de2379b4d331002ca8130fdc3128af50b429dec1ead548e6a"
FIELD_OFFSET_RESOLUTION: str = "641008105bc1cd15149cff209b7d7eecbf04880bbf60d3199e2b605daf71377f"
# Only an individually accepted OD-04 decision may add its complete immutable
# receipt hash here. No package exemptions or caller-provided approval map.
APPROVED_EXCEPTIONS: dict[str, str] = {
    FIELD_OFFSET_EXCEPTION: "0ae0ae6628d6f53226e978015e792ac3b4b3e12deb11d887a4d8811004dedb75",
    SERVICE_FIXTURE_EXCEPTION: "e7ecb7d31ac4d714c0c525bd85879b8ad77bcd18679dde3dba29a55df07fffb4",
    "OD-04-URL-20261124": "826379ba95a5bcd0840aa399925d9216535164d34eecb5b3f24bad77b46a30b7",
    "OD-04-PIN-PROJECT-LITE-20261202": "cbc892db5464afaaeb24342d6b415810c740ef204591b71d7793f7b3a7ce734c",
    "OD-04-CURVE25519-DALEK-20261202": "f801568f1f44a1f33c8697e2673aa1ea5df85dd7813c2b46fd2c6f2edbf58eb3",
    SERDE_JSON_EXCEPTION: "c630b524c9b60392bec02da8e4657390143cab2bfaac07f51120f50ed90074f0",
    SERVICE_FIXTURE_SERDE_JSON_EXCEPTION: "dd98262e75910ac6e170522f649356b3850a33ba084f350ec670b12304167ee0",
}
# A graph owner accepting an update registers its three-hash checkpoint in the
# same code review as the existing policy pin. This stores no duplicate graph.
# Prior concrete exception IDs stay attached to that exact accepted checkpoint.
APPROVED_BASELINES: dict[str, dict] = {
    # C424 B2 with Rust 1.101.0, update optional Roughtime SHA-2.
    "b64981336e91ccf1b93af8f46c7f0ac33ca0aab3751b9d3f4af20993ed7548e3": {
        "lockfile_sha256": "a0bde08d959d457632a16eba0e0d16f00aa3e5ccc57338160141a9861470e55d",
        "registry_sha256": "ff74f1a2c272e39948737c9b03e36d196ccf0e68071a00a8bb4df23c82068bc2",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            FIELD_OFFSET_EXCEPTION,
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124",
        ],
    },
    # C424 B1 with Rust 1.101.0, update the two metadata-only font packages.
    "6f3a07b3371f0b6be8d78d395e204cd9444b17f17dd0489d228b5b2675c42efc": {
        "lockfile_sha256": "251cf727c1f1fa0b9f1e799f8895fe5d8ab06ea6103ef0d39e5319aaaedeae23",
        "registry_sha256": "f222e43235a44bcd317a1b09fb7de31486302169716db1f7e6cee0c99890ce17",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            FIELD_OFFSET_EXCEPTION,
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124",
        ],
    },
    # C424 reproduces the unchanged C394 graph with Rust 1.101.0.
    "d1e4d4775de09b437fa38439f084dbfa1c5b9ab7cf4280e9097007456eccf0a6": {
        "lockfile_sha256": FIELD_OFFSET_PROPOSAL,
        "registry_sha256": "35c3d2ee9b3db8963e70b37b1943cab233c00f009fd276f0572ce6ce93ee3376",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            FIELD_OFFSET_EXCEPTION,
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124",
        ],
    },
    # Carry the one completed field-offset decision into ordinary successor resolutions.
    "9bb52e3cddebcbc497c3c56ebcb5a4e332be07d47a188f5798bc9eec31e4a9eb": {
        "lockfile_sha256": FIELD_OFFSET_PROPOSAL,
        "registry_sha256": "35c3d2ee9b3db8963e70b37b1943cab233c00f009fd276f0572ce6ce93ee3376",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            FIELD_OFFSET_EXCEPTION,
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124",
        ],
    },
    # Reproduce the same root lock with the standalone Core settlement test manifest.
    FIELD_OFFSET_BASELINE: {
        "lockfile_sha256": "b367cabc9d27677ec58c4bdb39c1113a19cce4b7feabfd6c0463b830924aff9c",
        "registry_sha256": "f1954ceeaef5c16f4cfc6bf3fcc6cfe619683fc735d4191cc3d1ab6d4d22352f",
        "exception_decisions": ["OD-04-CURVE25519-DALEK-20261202", "OD-04-PIN-PROJECT-LITE-20261202", "OD-04-SERDE-JSON-20261207", "OD-04-URL-20261124"]
    },
    # Preserve the exact registry cohort after the local KE Core edge.
    "705b3b1b1365ad950ca499f6272f3e786cfc3e55c2cb698d3fbfc4993651a540": {
        "lockfile_sha256": "b367cabc9d27677ec58c4bdb39c1113a19cce4b7feabfd6c0463b830924aff9c",
        "registry_sha256": "f1954ceeaef5c16f4cfc6bf3fcc6cfe619683fc735d4191cc3d1ab6d4d22352f",
        "exception_decisions": ["OD-04-CURVE25519-DALEK-20261202", "OD-04-PIN-PROJECT-LITE-20261202", "OD-04-SERDE-JSON-20261207", "OD-04-URL-20261124"]
    },
    # Preserve the ordinary Serde replacement and all earlier exceptions.
    "3038a945259e4a533bfc61b4bceac2cbb3a2299aaa394df3dfc7577db783864a": {
        "lockfile_sha256": "37c46405bd0d2d7dec6c8e563b208972b178706280b04a0e29ab49778bee4db9",
        "registry_sha256": "f1954ceeaef5c16f4cfc6bf3fcc6cfe619683fc735d4191cc3d1ab6d4d22352f",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124"
        ]
    },
    # Preserve the exact root serde_json update and prior approved decisions.
    "759d9481646b5384804c5ac3c241852b88144f5297a9f9c818b8efa5b5942e10": {
        "lockfile_sha256": "2c4acdd4a6a956aa9e8ae6452b2ca4cf61afda0cf32ad3ee92c0cab553f4cdb7",
        "registry_sha256": "3f4e119f0c073c2023f190a4ab779a08acbf438592269bce454b0d565cba9a9d",
        "exception_decisions": [
            "OD-04-CURVE25519-DALEK-20261202",
            "OD-04-PIN-PROJECT-LITE-20261202",
            "OD-04-SERDE-JSON-20261207",
            "OD-04-URL-20261124"
        ]
    },
    # Reproduce the unchanged root lock after the distinct pre-start compiler
    # fixture target and two Windows binding features were reviewed.
    'f56f1966d7428409d11ca691e91e5b4ac15ccd3ed45656b00f132f9be3a16857': {
        'lockfile_sha256': '62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085',
        'registry_sha256': 'dd7b718f15f4c573a99c22c77778e3f064c5a10e1e422210f48170e473c8d060',
        'exception_decisions': ['OD-04-CURVE25519-DALEK-20261202', 'OD-04-PIN-PROJECT-LITE-20261202', 'OD-04-URL-20261124'],
    },
    # Reproduce the unchanged graph for the reviewed grouped Core test target.
    '768070ba8317185e078cffe793455326327077898dbadc994c449a20bb8fcced': {
        'lockfile_sha256': '62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085',
        'registry_sha256': 'dd7b718f15f4c573a99c22c77778e3f064c5a10e1e422210f48170e473c8d060',
        'exception_decisions': ['OD-04-CURVE25519-DALEK-20261202', 'OD-04-PIN-PROJECT-LITE-20261202', 'OD-04-URL-20261124'],
    },
    # Preserve Curve25519, PPL and URL decisions after the reviewed crypto fix.
    "472c14557b03b2a730e122b091585be1b2d03ebcf4fe438785859ae3e288707e": {
        "lockfile_sha256": "62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085",
        "registry_sha256": "dd7b718f15f4c573a99c22c77778e3f064c5a10e1e422210f48170e473c8d060",
        "exception_decisions": ["OD-04-CURVE25519-DALEK-20261202", "OD-04-PIN-PROJECT-LITE-20261202", "OD-04-URL-20261124"],
    },
    # Preserve both exact urgent decisions after the PPL-only repair.
    '489b10ac82d59171936df9cb5c012a305e330682a32ed779936343bc529c177c': {
        "lockfile_sha256": 'bbce1b21a685af3d2f436ebb48efd51529ea03026ee3986ee9258dab89c6844b',
        "registry_sha256": '3efd24dde26aeef0f3a5f33c2c08e51f3d304ee922e95f1d8ca74a96db2a755d',
        "exception_decisions": ["OD-04-PIN-PROJECT-LITE-20261202", "OD-04-URL-20261124"],
    },
    # Calendar derivative and exact maintained time closure before the URL fix.
    "b4239fe2c90d8c7b9d17e2f76f0aaba87cf7f1a94e47f5617a906d21041a60c8": {
        "lockfile_sha256": "044f4a7e97a97da0400299a9990c5395bfc2ec8290e0d2ba25baa175f1c61d52",
        "registry_sha256": "274b0f0bf48cd012de23f8f9caae9e7ac1e1cd3a801474fefeec26f8f10ebe98",
        "exception_decisions": [],
    },
    # Carry the reviewed URL fix into the next ordinary resolution.
    "3e0b349b52653f49e2b956ba852141f4e9b38979bc2b88e475dfc71dadd2a311": {
        "lockfile_sha256": "d0cbe60cb93954940854e14cbf0b27f6d4edececcb06b79dd09377fbd5378515",
        "registry_sha256": "0cc517dee573f19743dcfcfdfcd3e7f133e42eca50235bbffd2f8280bab801d0",
        "exception_decisions": ["OD-04-URL-20261124"],
    },
    # Preserve the ordinary Roughtime graph and predecessor exception history.
    "c06cf3e63aabd26793e8fba2ea5067e89432aff24aed6ecd1bc6c6878ae94398": {
        "lockfile_sha256": "7c8b1bd0d043f7866f6c944dcdec97a187dcdb23c1b90a0dc055ccf672a9abb6",
        "registry_sha256": "f1b78dac9820da2b8cbb087b81cd73d9993c510159b119b0fd0a5df3b8e88f69",
        "exception_decisions": ["OD-04-URL-20261124"],
    },
    # Reproduce the unchanged lock with the standalone crypto lint policy.
    "7e538b900c20f5bd16077e04d044ff901a5f7ac8ffad8633dd514a4ee587281a": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged root lock with the protected timing peer manifest.
    "4ccec832343d1dfdf64136fd1e5510e4b64a7020d03934354c73996bc0c0d832": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged lock with the broker accept binding features.
    "a894496575978174be823de0ef8e0354a3fa219ffeee6e922cab0997e7d467ad": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged root lock with the private broker status codec manifest.
    "9cd2cc1fa25d1b816c9d066706aada4bf0c31363f2c73e4bfae2b868e6a5cf73": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged root lock with the broker runtime observation adapter.
    "fe13f2fca26a7a0b6c535009c70834b8f4c3524150abc381a2d9aa014bb0fdc1": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged root lock with the broker observation test manifest.
    "dfb5c017797054e31d46994c800285dd7cbdd23ea9d44e59be9dd34002b395b6": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Reproduce the unchanged root lock with the fixture ETW test manifest.
    "8902f77c0141c352531d7b7f917fb9621d83a2cb48824104dbbfea9ed4e071ee": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # Keep the same root graph after admitting the laboratory peer manifest.
    "130f428b965e1629ae848089611efcfe96dfd1265f3d324f2b78731e347e6a30": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
    # The native observation leaf adds exactly one local package and one Windows edge.
    "6109f9e3dddb5a48ac3b078e1ca56f1cd7f98ae04d6f39fcd5fa115a01f25308": {
        "lockfile_sha256": "26dd7d3427afd0b0907c48afc1bc6017bdd0242f1748884f7e2d848132c4e5db",
        "registry_sha256": BASELINE_REGISTRY,
        "exception_decisions": [],
    },
}
MAX_LOCK_BYTES = 4 * 1024 * 1024
MAX_RECORD_BYTES = 2 * 1024 * 1024
MAX_MANIFEST_BYTES = 512 * 1024
MAX_CONFIGURATION_BYTES = 64 * 1024
MAX_TOOL_BYTES = 128 * 1024 * 1024
MAX_PACKAGES = 768
HEX = re.compile(r"[a-f0-9]{64}")
NAME = re.compile(r"[A-Za-z0-9_-]{1,128}")
VERSION = re.compile(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:[-+][0-9A-Za-z.-]+)?")


class Incomplete(ValueError):
    """Age selection/admission is incomplete, never an implicit exception."""


def canonical(value) -> str:
    """Hash finite JSON without an embedded self-pin."""
    try:
        data = json.dumps(value, sort_keys=True, separators=(",", ":"),
                          ensure_ascii=True, allow_nan=False).encode()
    except (TypeError, ValueError, UnicodeError, RecursionError) as error:
        raise Incomplete("Invalid age-admission representation.") from error
    if len(data) > MAX_RECORD_BYTES:
        raise Incomplete("Age-admission record exceeds its byte budget.")
    return hashlib.sha256(data).hexdigest()


def _hash(value):
    return type(value) is str and HEX.fullmatch(value) is not None


def _identity(item):
    if (type(item) is not dict or set(item) != {"name", "version", "source", "checksum"}
            or type(item["name"]) is not str or NAME.fullmatch(item["name"]) is None
            or type(item["version"]) is not str or VERSION.fullmatch(item["version"]) is None
            or item["source"] != REGISTRY or not _hash(item["checksum"])):
        raise Incomplete("Unadmitted registry identity in cooldown evidence.")
    return tuple(item[key] for key in ("name", "version", "source", "checksum"))


def _records(items):
    if type(items) is not list or len(items) > MAX_PACKAGES:
        raise Incomplete("Registry age inventory exceeds its package budget.")
    keys = [_identity(item) for item in items]
    if len(keys) != len(set(keys)) or keys != sorted(keys):
        raise Incomplete("Registry age identities must be sorted and unique.")
    return keys


def _ordered(keys):
    return [dict(zip(("name", "version", "source", "checksum"), key)) for key in sorted(keys)]


def lock_document(data: bytes):
    """Read a bounded literal graph, preserving every package/edge for replay."""
    if type(data) is not bytes or len(data) > MAX_LOCK_BYTES:
        raise Incomplete("Lockfile exceeds its byte budget.")
    try:
        value = tomllib.loads(data.decode("utf-8"))
    except (ValueError, UnicodeError) as error:
        raise Incomplete("Invalid lockfile representation.") from error
    if (set(value) != {"version", "package"} or value["version"] != 4
            or type(value["package"]) is not list or len(value["package"]) > MAX_PACKAGES):
        raise Incomplete("Cooldown resolution requires an admitted version-4 lock graph.")
    identities = []
    for item in value["package"]:
        if (type(item) is not dict or not {"name", "version"} <= set(item)
                or set(item) - {"name", "version", "source", "checksum", "dependencies"}
                or type(item["name"]) is not str or NAME.fullmatch(item["name"]) is None
                or type(item["version"]) is not str or VERSION.fullmatch(item["version"]) is None
                or type(item.get("dependencies", [])) is not list
                or any(type(edge) is not str or len(edge) > 512 for edge in item.get("dependencies", []))):
            raise Incomplete("Unadmitted locked package/edge representation.")
        identities.append((item["name"], item["version"], item.get("source")))
        if "source" in item:
            _identity({key: item.get(key) for key in ("name", "version", "source", "checksum")})
        elif "checksum" in item:
            raise Incomplete("Local locked packages cannot acquire a registry checksum.")
    if len(identities) != len(set(identities)):
        raise Incomplete("Duplicate locked package identity.")
    return value


def registry_records(lock: bytes):
    return _ordered(_identity({key: item[key] for key in ("name", "version", "source", "checksum")})
                    for item in lock_document(lock)["package"] if "source" in item)


def require_reproduced_lock(generated, proposed=None):
    """An imported lock must reproduce every package/edge, not just versions."""
    document = lock_document(generated)
    if proposed is not None and document != lock_document(proposed):
        raise Incomplete("Imported lock does not reproduce the complete accepted-baseline graph/edges.")
    return document


def policy_records(policy):
    """Use existing source records; do not duplicate a complete provenance map."""
    records = [dict(name=p["name"], version=p["version"], source=REGISTRY, checksum=p["checksum"])
               for field in ("packages", "metadata_only_packages") for p in policy[field]]
    result = _ordered(_identity(item) for item in records)
    _records(result)
    return result


def baseline_admission():
    """Only the exact previously accepted graph receives grandfather status."""
    return {"schema_version": 1, "policy": dict(POLICY), "status": "accepted-baseline",
            "baseline_lockfile_sha256": BASELINE_LOCK,
            "baseline_registry_sha256": BASELINE_REGISTRY, "resolution": None}


def validate_admission_shape(value):
    """Check the closed record form; this is expressly not age authority."""
    if (type(value) is not dict or set(value) != set(baseline_admission())
            or type(value["schema_version"]) is not int or value["schema_version"] != 1
            or value["policy"] != POLICY or not _hash(value["baseline_lockfile_sha256"])
            or not _hash(value["baseline_registry_sha256"])
            or value["status"] not in ("accepted-baseline", "resolved")
            or value["status"] == "accepted-baseline" and value["resolution"] is not None
            or value["status"] == "resolved" and type(value["resolution"]) is not dict):
        raise Incomplete("Dependency policy lacks its selected 14-day graph admission shape.")
    canonical(value)


def accepted_checkpoint(admission_sha256):
    """Resolve only a code-owned previously accepted graph/admission pair."""
    initial = {"lockfile_sha256": BASELINE_LOCK, "registry_sha256": BASELINE_REGISTRY,
               "exception_decisions": []}
    if admission_sha256 == canonical(baseline_admission()):
        return initial
    value = APPROVED_BASELINES.get(admission_sha256)
    if (not _hash(admission_sha256) or type(value) is not dict
            or set(value) != set(initial) or not _hash(value["lockfile_sha256"])
            or not _hash(value["registry_sha256"]) or type(value["exception_decisions"]) is not list
            or any(type(item) is not str or not 0 < len(item) <= 256 for item in value["exception_decisions"])
            or value["exception_decisions"] != sorted(set(value["exception_decisions"]))):
        raise Incomplete("Baseline graph/admission is not a code-owned accepted checkpoint.")
    return value


def _utc(value):
    if type(value) is not str or not re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", value):
        raise Incomplete("Publication/resolution time must be explicit UTC seconds.")
    try:
        return datetime.strptime(value, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc)
    except ValueError as error:
        raise Incomplete("Invalid publication/resolution UTC time.") from error


def _stamp(value):
    return value.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def resolution_lockfile(scope: str) -> str:
    """Select a fixed owned lock; arbitrary paths never select Cargo inputs."""
    if scope == "service-fixture":
        return SERVICE_FIXTURE_LOCK
    if scope in {"cng-lifecycle", "nts-ke-peer"}:
        return CNG_LOCK
    if scope not in {"product", "standalone"}:
        raise Incomplete("Unknown dependency resolution scope.")
    return "Cargo.lock"


def resolution_command(cargo: str | Path, operation: str, package: str | None = None,
                       version: str | None = None, *, scope: str = "product") -> list[str]:
    """Construct one fixed metadata-only operation; no free-form Cargo argv."""
    resolution_lockfile(scope)
    if scope == "cng-lifecycle" and (operation, package, version) != ("workspace", None, None):
        raise Incomplete("CNG lifecycle resolution requires its fixed ordinary workspace operation.")
    if scope == "nts-ke-peer" and (operation, package, version) != ("precise", "pin-project-lite@0.2.17", "0.2.19"):
        raise Incomplete("NTS-KE peer resolution requires its exact ordinary precise update.")
    command: list[str]
    if operation == "precise":
        parts: list[str] = package.split("@") if type(package) is str else []
        if (len(parts) not in (1, 2) or NAME.fullmatch(parts[0]) is None or parts[0].startswith("-")
                or len(parts) == 2 and VERSION.fullmatch(parts[1]) is None
                or type(version) is not str or VERSION.fullmatch(version) is None):
            raise Incomplete("Precise resolution requires an exact package/version.")
        command = [str(cargo), "update", "--package", package, "--precise", version]
    else:
        if operation not in {"workspace", "initial"} or package is not None or version is not None:
            raise Incomplete("Unknown or unstructured dependency resolution operation.")
        command = [str(cargo), *(["update", "--workspace"] if operation == "workspace" else ["generate-lockfile"])]
    if scope == "service-fixture":
        if operation == "initial":
            raise Incomplete("Service fixture resolution requires its retained baseline lock.")
        command += ["--manifest-path", "/work/project/" + SERVICE_FIXTURE_MANIFEST]
    elif scope in {"cng-lifecycle", "nts-ke-peer"}:
        command += ["--manifest-path", "/work/project/" + CNG_MANIFEST]
    return command


def validate_exception(value: object, *, scope: str | None = None) -> dict:
    """Require one already approved complete decision, never a supplied name."""
    if scope == "cng-lifecycle":
        raise Incomplete("CNG lifecycle resolution cannot use a registry exception.")
    if scope == "nts-ke-peer":
        raise Incomplete("NTS-KE peer resolution requires ordinary policy without an exception.")
    if (type(value) is not dict or set(value) != {"decision_id", "decision_ref", "decision_sha256",
            "requested_package", "requested_version", "reason", "primary_fix_evidence", "targets",
            "features", "delta_sha256"}
            or type(value["decision_id"]) is not str
            or APPROVED_EXCEPTIONS.get(value["decision_id"]) != canonical(value)
            or not _hash(value["decision_sha256"]) or not _hash(value["delta_sha256"])):
        raise Incomplete("No individually admitted OD-04 cooldown exception matches this receipt.")
    if scope is not None and (
        (scope == "service-fixture") != (value["decision_id"] in (
            SERVICE_FIXTURE_EXCEPTION, SERVICE_FIXTURE_SERDE_JSON_EXCEPTION))
        or value["decision_id"] in (SERDE_JSON_EXCEPTION, FIELD_OFFSET_EXCEPTION) and scope != "product"
    ):
        raise Incomplete("Cooldown exception belongs to another resolution scope.")
    return value


def require_field_offset_proposal(
    admission: str | None, original: str | None, proposed: str | None, manifests: str,
    configuration: str, cargo: str,
) -> None:
    """Bind readback of the completed update to its exact root, proposal and tool context."""
    if (admission != FIELD_OFFSET_BASELINE
            or original != accepted_checkpoint(FIELD_OFFSET_BASELINE)["lockfile_sha256"]
            or proposed != FIELD_OFFSET_PROPOSAL or manifests != FIELD_OFFSET_MANIFESTS
            or configuration != "0f56f93b35b5d85a490afe3d62f53511f5697465b0d18564ffee805b761232a5"
            or cargo != "84d55d77232a921da96bcf2e1f78532ef5c5221803aae4448d9e220d48ebd808"):
        raise Incomplete("Field-offset exception requires its exact root baseline, proposal, manifests and tools.")


def require_serde_json_proposal(
    baseline: str, proposed: str | None, manifest: str | None, *, scope: str = "product",
) -> None:
    """Bind the selected exception to its exact lock and manifest proposal."""
    if scope == "service-fixture":
        if (baseline != SERVICE_FIXTURE_PPL_LOCK or proposed != SERVICE_FIXTURE_SERDE_JSON_LOCK
                or manifest != SERVICE_FIXTURE_SERDE_JSON_MANIFEST):
            raise Incomplete("Fixture serde_json exception requires the approved nested baseline, proposed lock and manifest.")
        return
    if (baseline != "62f8c79167c0902fc00962be9e7de097f8b9d8296723cd85078e958fd50be085"
            or proposed != "2c4acdd4a6a956aa9e8ae6452b2ca4cf61afda0cf32ad3ee92c0cab553f4cdb7"
            or manifest != "7c2fa1f87b28f13546e819125077906600c7aec19d0c44ce130674a0fa679c2b"):
        raise Incomplete("Serde JSON exception requires the approved root baseline, proposed lock and UI manifest.")


def resolution_environment(toolchain, cargo_home, temporary, exception=None, *, scope: str = "product") -> dict[str, str]:
    """Build a fresh child environment; an override cannot leak to another call."""
    selected = {"PATH": f"{toolchain}/bin:/usr/bin:/bin", "CARGO_HOME": str(cargo_home),
                "RUSTC": str(Path(toolchain) / "bin/rustc"), "LANG": "C.UTF-8",
                "HOME": str(temporary), "TMPDIR": str(temporary), "CARGO_NET_RETRY": "0",
                "CARGO_HTTP_TIMEOUT": "8", "CARGO_BUILD_JOBS": "1", "RUST_TEST_THREADS": "1",
                "CARGO_REGISTRIES_CRATES_IO_PROTOCOL": "sparse"}
    if exception is not None:
        validate_exception(exception, scope=scope)
        if exception["decision_id"] == FIELD_OFFSET_EXCEPTION:
            raise Incomplete("The field-offset exception was already consumed.")
        selected["CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE"] = "allow"
    return selected


def _index_path(name):
    name = name.lower()
    if len(name) == 1:
        return "1/" + name
    if len(name) == 2:
        return "2/" + name
    if len(name) == 3:
        return "3/" + name[0] + "/" + name
    return name[:2] + "/" + name[2:4] + "/" + name


class ServiceFixtureCheckpoint(NamedTuple):
    """The exact fixture baseline and its historical resolver lineage."""

    lockfile_sha256: str
    registry_sha256: str
    prior_resolution_sha256: str | None
    retained_decisions: tuple[str, ...]


def service_fixture_checkpoint(
    exception: object, *, baseline_admission_sha256: str | None = None,
) -> ServiceFixtureCheckpoint:
    """Choose the current fixture baseline or read back exact predecessor evidence."""
    selected: dict | None = None if exception is None else validate_exception(exception, scope="service-fixture")
    if selected is None:
        retained_decisions: tuple[str, ...] = (SERVICE_FIXTURE_EXCEPTION, SERVICE_FIXTURE_SERDE_JSON_EXCEPTION)
        if baseline_admission_sha256 == SERVICE_FIXTURE_SERDE_JSON_RESOLUTION:
            return ServiceFixtureCheckpoint(
                SERVICE_FIXTURE_SERDE_JSON_LOCK, SERVICE_FIXTURE_SERDE_JSON_REGISTRY,
                SERVICE_FIXTURE_SERDE_JSON_RESOLUTION, retained_decisions,
            )
        if baseline_admission_sha256 == SERVICE_FIXTURE_ENGINE_RESOLUTION:
            return ServiceFixtureCheckpoint(
                SERVICE_FIXTURE_ENGINE_LOCK, SERVICE_FIXTURE_ENGINE_REGISTRY,
                SERVICE_FIXTURE_ENGINE_RESOLUTION, retained_decisions,
            )
        return ServiceFixtureCheckpoint(
            SERVICE_FIXTURE_CURRENT_LOCK, SERVICE_FIXTURE_CURRENT_REGISTRY,
            SERVICE_FIXTURE_CURRENT_RESOLUTION, retained_decisions,
        )
    if selected["decision_id"] == SERVICE_FIXTURE_SERDE_JSON_EXCEPTION:
        return ServiceFixtureCheckpoint(
            SERVICE_FIXTURE_PPL_LOCK, SERVICE_FIXTURE_PPL_REGISTRY,
            SERVICE_FIXTURE_PPL_RESOLUTION, (SERVICE_FIXTURE_EXCEPTION,),
        )
    return ServiceFixtureCheckpoint(SERVICE_FIXTURE_BASELINE_LOCK, SERVICE_FIXTURE_BASELINE_REGISTRY, None, ())


def require_cng_local_lock(data: bytes | None) -> None:
    """Require exact proposed successor bytes, complete local graph and unchanged registry."""
    if (type(data) is not bytes or len(data) > MAX_LOCK_BYTES
            or hashlib.sha256(data).hexdigest() != CNG_PROPOSED_LOCK
            or canonical(lock_document(data)) != CNG_PROPOSED_GRAPH
            or canonical(registry_records(data)) != CNG_BASELINE_REGISTRY):
        raise Incomplete("CNG lifecycle requires its exact reviewed local-only proposal and full graph.")


def _nts_ke_peer_owner() -> ModuleType:
    """Load the fixed accepted peer-input owner from the producer checkout."""
    owner: ModuleType = _load("cooldown_peer_input_owner", ROOT / CNG_INPUT_OWNER)
    if owner.NTS_KE_PEER_WORKSPACE != CNG_WORKSPACE:
        raise Incomplete("NTS-KE peer input owner differs from the fixed resolution scope.")
    return owner


def _require_nts_ke_peer_lock(data: bytes | None) -> None:
    """Admit only the reviewed successor bytes, full parsed graph and registry."""
    if (type(data) is not bytes or len(data) > MAX_LOCK_BYTES
            or hashlib.sha256(data).hexdigest() != NTS_KE_PEER_PROPOSAL
            or canonical(lock_document(data)) != NTS_KE_PEER_GRAPH
            or canonical(registry_records(data)) != NTS_KE_PEER_REGISTRY):
        raise Incomplete("NTS-KE peer resolution requires the exact reviewed proposal and full graph.")


def validate_resolution(record, candidate, *, scope="product", baseline_lock=None,
                        baseline_registry=None, candidate_lock_bytes: bytes | None = None,
                        candidate_configuration_bytes: bytes | None = None) -> None:
    """Verify complete delta reconstruction, fixed nested receipts and every newly selected age."""
    fields = {"scope", "baseline_lockfile_sha256", "baseline_registry_sha256", "candidate_lockfile_sha256",
              "candidate_graph_sha256", "candidate_registry_sha256", "operation", "package", "version",
              "started_utc", "finished_utc", "cutoff_utc", "cargo_sha256", "configuration_sha256",
              "manifests_sha256", "command", "exit_code", "failure", "added", "removed", "publication",
              "exception", "metadata_inventory_sha256", "result_sha256", "generated_lockfile_sha256"}
    fields.add("proposed_lockfile_sha256")
    fields.update({"baseline_admission_sha256", "retained_exception_decisions", "acquisition_filesystem"})
    if type(record) is not dict or set(record) != fields:
        raise Incomplete("Incomplete changed-graph cooldown decision.")
    if scope == "product":
        checkpoint = accepted_checkpoint(record["baseline_admission_sha256"])
        if (record["retained_exception_decisions"] != checkpoint["exception_decisions"]
                or baseline_lock is not None and baseline_lock != checkpoint["lockfile_sha256"]
                or baseline_registry is not None and baseline_registry != checkpoint["registry_sha256"]):
            raise Incomplete("Resolution substitutes its approved baseline or prior exception scope.")
        baseline_lock, baseline_registry = checkpoint["lockfile_sha256"], checkpoint["registry_sha256"]
    elif scope == "service-fixture":
        fixture: ServiceFixtureCheckpoint = service_fixture_checkpoint(
            record["exception"], baseline_admission_sha256=record["baseline_admission_sha256"],
        )
        if (baseline_lock != fixture.lockfile_sha256 or baseline_registry != fixture.registry_sha256
                or record["baseline_admission_sha256"] != fixture.prior_resolution_sha256
                or record["retained_exception_decisions"] != list(fixture.retained_decisions)
                or type(record["manifests_sha256"]) is not dict or SERVICE_FIXTURE_MANIFEST not in record["manifests_sha256"]):
            raise Incomplete("Service fixture resolution substitutes its retained baseline/manifest or exception history.")
    elif scope == "cng-lifecycle":
        if (baseline_lock is not None and baseline_lock != CNG_BASELINE_INPUTS["Cargo.lock"]
                or baseline_registry is not None and baseline_registry != CNG_BASELINE_REGISTRY
                or record["baseline_admission_sha256"] is not None or record["retained_exception_decisions"] != []
                or record["exception"] is not None or canonical(record["manifests_sha256"]) != CNG_ROOT_MANIFESTS):
            raise Incomplete("CNG lifecycle substitutes its fixed baseline, manifest context or ordinary policy.")
        baseline_lock, baseline_registry = CNG_BASELINE_INPUTS["Cargo.lock"], CNG_BASELINE_REGISTRY
        if (type(candidate_configuration_bytes) is not bytes or len(candidate_configuration_bytes) > MAX_CONFIGURATION_BYTES
                or hashlib.sha256(candidate_configuration_bytes).hexdigest() != CNG_ROOT_CONFIGURATION
                or record["configuration_sha256"] != CNG_ROOT_CONFIGURATION):
            raise Incomplete("CNG lifecycle requires its actual ordinary Cargo configuration bytes.")
        require_cng_local_lock(candidate_lock_bytes)
        if (record["candidate_lockfile_sha256"] != CNG_PROPOSED_LOCK
                or record["generated_lockfile_sha256"] != CNG_PROPOSED_LOCK
                or record["proposed_lockfile_sha256"] != CNG_PROPOSED_LOCK
                or record["candidate_graph_sha256"] != CNG_PROPOSED_GRAPH
                or record["candidate_registry_sha256"] != CNG_BASELINE_REGISTRY):
            raise Incomplete("CNG lifecycle receipt differs from the exact reproduced local graph.")
    elif scope == "nts-ke-peer":
        peer_owner: ModuleType = _nts_ke_peer_owner()
        inputs: dict[str, str] = NTS_KE_PEER_BASELINE_INPUTS
        if (baseline_lock is not None and baseline_lock != inputs["Cargo.lock"]
                or baseline_registry is not None and baseline_registry != CNG_BASELINE_REGISTRY
                or record["baseline_admission_sha256"] is not None or record["retained_exception_decisions"] != []
                or record["exception"] is not None or type(record["manifests_sha256"]) is not dict
                or "Cargo.toml" not in record["manifests_sha256"]
                or record["manifests_sha256"].get(CNG_MANIFEST) != inputs["Cargo.toml"]):
            raise Incomplete("NTS-KE peer resolution substitutes its accepted baseline, manifest or ordinary policy.")
        baseline_lock, baseline_registry = inputs["Cargo.lock"], CNG_BASELINE_REGISTRY
        if (type(candidate_configuration_bytes) is not bytes or len(candidate_configuration_bytes) > MAX_CONFIGURATION_BYTES
                or hashlib.sha256(candidate_configuration_bytes).hexdigest() != record["configuration_sha256"]):
            raise Incomplete("NTS-KE peer receipt lacks its actual Cargo configuration bytes.")
        try:
            peer_owner.ENV.require_cargo_configuration(tomllib.loads(candidate_configuration_bytes.decode("utf-8")))
        except (ValueError, RuntimeError) as error:
            raise Incomplete("NTS-KE peer receipt requires the ordinary Cargo configuration.") from error
        _require_nts_ke_peer_lock(candidate_lock_bytes)
        if (record["candidate_lockfile_sha256"] != NTS_KE_PEER_PROPOSAL
                or record["proposed_lockfile_sha256"] != NTS_KE_PEER_PROPOSAL
                or record["generated_lockfile_sha256"] != NTS_KE_PEER_PROPOSAL
                or record["candidate_graph_sha256"] != NTS_KE_PEER_GRAPH
                or record["candidate_registry_sha256"] != NTS_KE_PEER_REGISTRY):
            raise Incomplete("NTS-KE peer receipt differs from the exact reproduced lock and full graph.")
    elif scope != "standalone" or record["baseline_admission_sha256"] is not None or record["retained_exception_decisions"]:
        raise Incomplete("Standalone selection cannot claim product baseline authority.")
    if (record["scope"] != scope or record["baseline_lockfile_sha256"] != baseline_lock
            or record["baseline_registry_sha256"] != baseline_registry
            or type(record["exit_code"]) is not int or record["exit_code"] != 0 or record["failure"] is not None):
        raise Incomplete("Changed graph lacks successful baseline reproduction.")
    if (record["generated_lockfile_sha256"] != record["candidate_lockfile_sha256"]
            or record["proposed_lockfile_sha256"] is not None and not _hash(record["proposed_lockfile_sha256"])):
        raise Incomplete("Age evidence substitutes an imported lock for the reproduced candidate.")
    capacity = record["acquisition_filesystem"]
    if (type(capacity) is not dict or set(capacity) != {"bytes", "inodes", "device"}
            or any(type(capacity[key]) is not int for key in capacity)
            or not 0 < capacity["bytes"] <= 512 * 1024 ** 2
            or not 0 < capacity["inodes"] <= 16384 or capacity["device"] <= 0):
        raise Incomplete("Resolution lacks its finite acquisition filesystem identity.")
    for key in ("candidate_lockfile_sha256", "candidate_graph_sha256", "candidate_registry_sha256", "cargo_sha256",
                "configuration_sha256", "metadata_inventory_sha256", "result_sha256", "generated_lockfile_sha256"):
        if not _hash(record[key]):
            raise Incomplete("Changed graph lacks a complete input/result identity.")
    if (type(record["command"]) is not list or not record["command"] or record["command"][0] != "/toolchain/bin/cargo"
            or record["command"] != resolution_command(record["command"][0], record["operation"], record["package"], record["version"], scope=scope)):
        raise Incomplete("Unreviewed Cargo configuration/argument override in age evidence.")
    start, end, cutoff = (_utc(record[key]) for key in ("started_utc", "finished_utc", "cutoff_utc"))
    if end < start or end - start > timedelta(seconds=300) or cutoff != start - timedelta(days=14):
        raise Incomplete("Age decision has the wrong interval or cutoff.")
    current, added, removed = set(_records(candidate)), set(_records(record["added"])), set(_records(record["removed"]))
    if (not added <= current or removed & current or added & removed
            or canonical(_ordered((current - added) | removed)) != baseline_registry
            or record["candidate_registry_sha256"] != canonical(candidate)):
        raise Incomplete("Changed graph omits, substitutes or invents a baseline/transitive delta.")
    if scope == "cng-lifecycle" and (added or removed):
        raise Incomplete("CNG lifecycle cannot change any registry identity.")
    if scope == "nts-ke-peer" and (added != {NTS_KE_PEER_ADDED} or removed != {NTS_KE_PEER_REMOVED}):
        raise Incomplete("NTS-KE peer resolution changes more than its selected registry identity.")
    exception = record["exception"]
    if exception is not None:
        validate_exception(exception, scope=scope)
        if (record["operation"] != "precise" or record["package"] != exception["requested_package"]
                or record["version"] != exception["requested_version"]
                or exception["delta_sha256"] != canonical({"added": record["added"], "removed": record["removed"]})):
            raise Incomplete("Urgent approval does not bind the complete actual resolution delta.")
        if exception["decision_id"] == FIELD_OFFSET_EXCEPTION:
            require_field_offset_proposal(
                record["baseline_admission_sha256"], record["baseline_lockfile_sha256"],
                record["proposed_lockfile_sha256"], canonical(record["manifests_sha256"]),
                record["configuration_sha256"], record["cargo_sha256"],
            )
            if (record["candidate_lockfile_sha256"] != FIELD_OFFSET_PROPOSAL
                    or record["candidate_graph_sha256"] != FIELD_OFFSET_GRAPH):
                raise Incomplete("Field-offset exception requires the exact reproduced lock bytes and graph.")
    publication = record["publication"]
    if type(publication) is not list or len(publication) != len(added):
        raise Incomplete("Publication-time evidence omits a changed registry version.")
    seen = set()
    for item in publication:
        if (type(item) is not dict or set(item) != {"package", "published_utc", "source_url", "index_record_sha256", "index_record"}
                or not _hash(item["index_record_sha256"])):
            raise Incomplete("Invalid registry publication evidence.")
        key = _identity(item["package"])
        if key not in added or key in seen or item["source_url"] != "https://index.crates.io/" + _index_path(key[0]):
            raise Incomplete("Publication evidence names a wrong or duplicate registry version/source.")
        seen.add(key)
        published = item["published_utc"]
        raw = item["index_record"]
        if (type(raw) is not dict or canonical(raw) != item["index_record_sha256"]
                or (raw.get("name"), raw.get("vers"), raw.get("cksum"), raw.get("pubtime"))
                   != (key[0], key[1], key[3], published)):
            raise Incomplete("Selected raw index record/publication fields do not match age evidence.")
        if scope == "nts-ke-peer" and raw.get("yanked") is not False:
            raise Incomplete("NTS-KE peer requires an explicitly unyanked selected sparse record.")
        if exception is not None and exception["decision_id"] == FIELD_OFFSET_EXCEPTION:
            if (raw.get("yanked") is not False or item["index_record_sha256"] != FIELD_OFFSET_INDEX
                    or _utc(published) > start):
                raise Incomplete("Field-offset exception requires the reviewed unyanked sparse record.")
        if scope == "product" and raw.get("yanked") is not False:
            raise Incomplete("Product resolution requires an explicitly unyanked selected sparse record.")
        if exception is None and (published is None or _utc(published) > cutoff):
            raise Incomplete("New registry version has unverified or insufficient publication age.")
        if published is not None:
            _utc(published)
    if (type(record["manifests_sha256"]) is not dict or not record["manifests_sha256"]
            or len(record["manifests_sha256"]) > 512
            or any(type(name) is not str or not name.endswith("Cargo.toml") or Path(name).is_absolute()
                   or ".." in Path(name).parts or not _hash(value)
                   for name, value in record["manifests_sha256"].items())):
        raise Incomplete("Changed graph lacks exact candidate manifests.")
    if exception is not None and exception["decision_id"] in (SERDE_JSON_EXCEPTION, SERVICE_FIXTURE_SERDE_JSON_EXCEPTION):
        selected_manifest: str = SERVICE_FIXTURE_MANIFEST if scope == "service-fixture" else SERDE_JSON_MANIFEST
        require_serde_json_proposal(record["baseline_lockfile_sha256"], record["proposed_lockfile_sha256"],
                                    record["manifests_sha256"].get(selected_manifest), scope=scope)
        if record["candidate_lockfile_sha256"] != record["proposed_lockfile_sha256"]:
            raise Incomplete("Serde JSON exception requires exact generated lock bytes.")
    record_digest: str = canonical(record)
    if (exception is not None and exception["decision_id"] == FIELD_OFFSET_EXCEPTION
            and record_digest != FIELD_OFFSET_RESOLUTION):
        raise Incomplete("Evidence differs from the completed field-offset resolution.")
    if (scope == "service-fixture" and record["baseline_admission_sha256"] == SERVICE_FIXTURE_ENGINE_RESOLUTION
            and record_digest != SERVICE_FIXTURE_CORE_RESOLUTION):
        raise Incomplete("Historical Core settlement resolution differs from its exact reproduced successor.")


def validate_policy_admission(policy):
    """Shared pre-publication boundary for policy, lock and vendor consumers."""
    value = policy.get("cooldown_admission")
    validate_admission_shape(value)
    expected = baseline_admission()
    if (type(value) is not dict or set(value) != set(expected)
            or type(value["schema_version"]) is not int or value["schema_version"] != 1 or value["policy"] != POLICY):
        raise Incomplete("Dependency policy lacks its selected 14-day graph admission.")
    candidate = policy_records(policy)
    if value["status"] == "accepted-baseline":
        if (value != expected or policy["lockfile_sha256"] != BASELINE_LOCK
                or canonical(candidate) != BASELINE_REGISTRY):
            raise Incomplete("Only the exact accepted pre-cooldown graph is grandfathered.")
    elif value["status"] == "resolved":
        record = value["resolution"]
        if (type(record) is not dict or value["baseline_lockfile_sha256"] != record.get("baseline_lockfile_sha256")
                or value["baseline_registry_sha256"] != record.get("baseline_registry_sha256")):
            raise Incomplete("Changed graph substitutes its accepted baseline.")
        validate_resolution(record, candidate)
        if (record["candidate_lockfile_sha256"] != policy["lockfile_sha256"]
                or any(record["manifests_sha256"].get(name) != digest for name, digest in policy["manifests_sha256"].items())):
            raise Incomplete("Age decision belongs to another lockfile/manifest candidate.")
    else:
        raise Incomplete("Unknown graph cooldown status.")


def validate_root_admission(root, policy):
    """Bind reviewed policy age evidence to actual current lock/config bytes."""
    validate_policy_admission(policy)
    root = Path(root)
    for name, digest in policy["manifests_sha256"].items():
        path = Path(name)
        if (path.is_absolute() or ".." in path.parts or not name.endswith("Cargo.toml")
                or hashlib.sha256(read_input(root / path, MAX_MANIFEST_BYTES)).hexdigest() != digest):
            raise Incomplete("Actual manifest context differs from its accepted graph.")
    environment = _load("cooldown_root_environment", ROOT / "scripts/check-environment.py")
    config = read_input(root / ".cargo/config.toml", MAX_CONFIGURATION_BYTES)
    environment.require_cargo_configuration(tomllib.loads(config.decode("utf-8")))
    lock = read_input(root / "Cargo.lock", MAX_LOCK_BYTES)
    if hashlib.sha256(lock).hexdigest() != policy["lockfile_sha256"] or registry_records(lock) != policy_records(policy):
        raise Incomplete("Actual graph differs from its age/source admission.")
    record = policy["cooldown_admission"]["resolution"]
    if record is not None:
        tools = _strict_json(read_input(root / "policy/tool-manifest.json", MAX_RECORD_BYTES))
        if (record["cargo_sha256"] != tools["rust"]["linux_binary_sha256"]["cargo"]
                or record["configuration_sha256"] != hashlib.sha256(config).hexdigest()
                or record["candidate_graph_sha256"] != canonical(lock_document(lock))):
            raise Incomplete("Actual compiler/configuration/full lock graph differs from age evidence.")
        for name, digest in record["manifests_sha256"].items():
            observed: str = hashlib.sha256(read_input(root / name, MAX_MANIFEST_BYTES)).hexdigest()
            if observed == digest:
                if name == SERVICE_FIXTURE_MANIFEST:
                    fixture_lock: str | None = {
                        SERVICE_FIXTURE_ENGINE_MANIFEST: SERVICE_FIXTURE_ENGINE_LOCK,
                        SERVICE_FIXTURE_CURRENT_MANIFEST: SERVICE_FIXTURE_CURRENT_LOCK,
                    }.get(digest)
                    if (fixture_lock is not None
                            and hashlib.sha256(read_input(root / SERVICE_FIXTURE_LOCK, MAX_LOCK_BYTES)).hexdigest()
                            != fixture_lock):
                        raise Incomplete("Actual complete resolution manifest context differs from the fixture lock.")
                continue
            # The root resolver retained the independent fixture's predecessor
            # manifest. Admit only this separately reproduced dev-only successor.
            if (name == SERVICE_FIXTURE_MANIFEST and digest == SERVICE_FIXTURE_SERDE_JSON_BASELINE_MANIFEST
                    and observed == SERVICE_FIXTURE_SERDE_JSON_MANIFEST
                    and canonical(policy["cooldown_admission"]) == ROOT_RESOLUTION_BEFORE_FIXTURE_SERDE_JSON
                    and hashlib.sha256(read_input(root / SERVICE_FIXTURE_LOCK, MAX_LOCK_BYTES)).hexdigest()
                    == SERVICE_FIXTURE_SERDE_JSON_LOCK):
                continue
            raise Incomplete("Actual complete resolution manifest context differs.")
    return policy["cooldown_admission"]


def _load(name, path):
    specification = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(specification)
    specification.loader.exec_module(module)
    return module


@lru_cache(maxsize=1)
def _input_custody():
    return _load("cooldown_bounded_input_custody", ROOT / "tools/crypto-aes-siv-witness/fuzz/input_custody.py")


def read_input(path, maximum):
    """Reuse descriptor/ancestor custody and reserve size before body allocation."""
    try:
        return _input_custody().read_file(Path(path), maximum=maximum)
    except RuntimeError as error:
        raise Incomplete("Cooldown input is unavailable, redirected or exceeds its byte bound.") from error


def digest_input(path, maximum):
    """Hash through the same bounded descriptor owner without body allocation."""
    try:
        return _input_custody().digest(Path(path), maximum=maximum)
    except RuntimeError as error:
        raise Incomplete("Cooldown input identity is unavailable, redirected or exceeds its byte bound.") from error


def _tool_digest(path, expected=None):
    digest = digest_input(path, MAX_TOOL_BYTES)
    if expected is not None and digest != expected:
        raise Incomplete("Resolution executable digest differs from the admitted compiler cohort.")
    return digest


def _strict_json(data):
    if type(data) is not bytes or len(data) > MAX_RECORD_BYTES:
        raise Incomplete("Raw cooldown JSON exceeds its byte bound.")
    def pairs(items):
        value = {}
        for key, item in items:
            if key in value:
                raise Incomplete("Duplicate JSON field in cooldown evidence.")
            value[key] = item
        return value
    def constant(_value):
        raise Incomplete("Nonfinite JSON field in cooldown evidence.")
    try:
        return json.loads(data, object_pairs_hook=pairs, parse_constant=constant)
    except (ValueError, UnicodeError, RecursionError) as error:
        raise Incomplete("Invalid JSON cooldown evidence.") from error


def _publication(cargo_home, added, snapshot):
    """Read exact checksum/version records Cargo acquired from its sparse index."""
    result = []
    for package in added:
        matches = list((cargo_home / "registry/index").glob("*/.cache/" + _index_path(package["name"])))
        if len(matches) != 1:
            raise Incomplete("Missing or ambiguous acquired sparse publication metadata.")
        data = snapshot.CUSTODY.read_file(matches[0], maximum=snapshot.MAX_FILE_BYTES)
        rows = []
        # Cargo's local sparse cache has NUL-delimited header/version/JSON
        # records. A future incompatible format fails closed, never guesses age.
        for field in data.split(b"\0"):
            if field.startswith(b"{"):
                item = _strict_json(field)
                if item.get("name") == package["name"] and item.get("vers") == package["version"]:
                    rows.append(item)
        if len(rows) != 1 or rows[0].get("cksum") != package["checksum"]:
            raise Incomplete("Acquired publication metadata differs from the selected checksum/version.")
        row = rows[0]
        published = row.get("pubtime")
        if published is not None:
            _utc(published)
        result.append({"package": package, "published_utc": published,
                       "source_url": "https://index.crates.io/" + _index_path(package["name"]),
                       "index_record_sha256": canonical(row), "index_record": row})
    return result


def _manifest_context(project, files):
    """Bound the actual manifest context and reject unselected acquisition routes."""
    manifests = {}
    for name, digest in files.items():
        if name.endswith("Cargo.toml"):
            manifests[name] = digest
            document = tomllib.loads(read_input(project / name, MAX_MANIFEST_BYTES).decode("utf-8"))
            def dependency(item):
                if type(item) is not dict:
                    return
                if "git" in item or item.get("registry", "crates-io") != "crates-io":
                    raise Incomplete("Git/custom-registry transitions need separate source/age admission.")
                if "path" in item:
                    path = item["path"]
                    if (type(path) is not str or Path(path).is_absolute()
                            or not (project / name).parent.joinpath(path).resolve(strict=True).is_relative_to(project)):
                        raise Incomplete("Local dependency path escapes the owned candidate.")
            def inspect(value):
                if type(value) is not dict:
                    return
                for key, item in value.items():
                    if key in {"dependencies", "dev-dependencies", "build-dependencies", "dev_dependencies", "build_dependencies"} and type(item) is dict:
                        for declared in item.values():
                            dependency(declared)
                    elif key == "patch" and type(item) is dict:
                        for origin, declarations in item.items():
                            if origin != "crates-io" or type(declarations) is not dict:
                                raise Incomplete("Custom-registry patch transitions need separate admission.")
                            for declared in declarations.values():
                                dependency(declared)
                    elif key == "replace":
                        raise Incomplete("Replacement routing is not an admitted cooldown update path.")
                    inspect(item)
            inspect(document)
    if not manifests or "Cargo.toml" not in manifests or len(manifests) > 512:
        raise Incomplete("Missing or excessive candidate manifest inventory.")
    return manifests


def _sandbox(toolchain, work, environment, command):
    """Isolate metadata acquisition with public network but no host write mounts."""
    bwrap, prlimit = shutil.which("bwrap"), shutil.which("prlimit")
    if not bwrap or not prlimit:
        raise Incomplete("Cooldown resolution requires the existing isolated acquisition tools.")
    argv = [bwrap, "--unshare-all", "--share-net", "--die-with-parent", "--new-session",
            "--cap-drop", "ALL", "--clearenv"]
    for path in ("/usr", "/bin", "/lib", "/lib64", "/etc/alternatives", "/etc/ld.so.cache",
                 "/etc/ssl/certs", "/etc/resolv.conf", "/etc/hosts", "/etc/nsswitch.conf"):
        if Path(path).exists():
            argv += ["--ro-bind", path, path]
    argv += ["--ro-bind", str(toolchain), "/toolchain", "--bind", str(work), "/work",
             "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--chdir", "/work/project"]
    for key, value in environment.items():
        argv += ["--setenv", key, value]
    return argv + ["--", prlimit, "--nproc=128", "--", *command]


def _output_parent(output, snapshot):
    """Bind a private canonical parent; aliases never become publication paths."""
    before = snapshot.regular_root(output.parent)
    if (output.resolve(strict=False) != output or before.st_uid != os.getuid()
            or before.st_mode & 0o077 or output.exists() or output.is_symlink()):
        raise Incomplete("Fresh resolution output requires a private owned canonical parent.")
    return snapshot.stamp(before)


def _publish(output, payloads, snapshot, before):
    """Publish through owned descriptors after rechecking parent custody."""
    if (type(payloads) is not dict or set(payloads) != {"Cargo.lock", "cooldown-resolution.json", "resolver-result.json"}
            or any(type(data) is not bytes or len(data) > (MAX_LOCK_BYTES if name == "Cargo.lock" else MAX_RECORD_BYTES)
                   for name, data in payloads.items())):
        raise Incomplete("Resolution publication requires its exact bounded lock/decision/result inventory.")
    if _output_parent(output, snapshot) != before:
        raise Incomplete("Resolution output parent changed before publication.")
    parent = os.open(output.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    child = None
    created = False
    try:
        if snapshot.stamp(os.fstat(parent)) != before:
            raise Incomplete("Resolution output parent descriptor differs.")
        os.mkdir(output.name, mode=0o700, dir_fd=parent)
        created = True
        child = os.open(output.name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC, dir_fd=parent)
        for name, data in payloads.items():
            descriptor = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600, dir_fd=child)
            with os.fdopen(descriptor, "wb") as stream:
                stream.write(data)
        parent_path = snapshot.regular_root(output.parent)
        if (parent_path.st_dev, parent_path.st_ino) != (os.fstat(parent).st_dev, os.fstat(parent).st_ino):
            raise Incomplete("Resolution output parent was replaced during publication.")
    except BaseException:
        if created and child is not None:
            for name in payloads:
                try:
                    os.unlink(name, dir_fd=child)
                except FileNotFoundError:
                    pass
            os.rmdir(output.name, dir_fd=parent)
        raise
    finally:
        if child is not None:
            os.close(child)
        os.close(parent)


def resolve(args):
    """Reproduce one structured update, then export a new lock/decision only.

    The caller owns/provisions the existing finite acquisition filesystem and a
    private candidate source snapshot. This function neither edits the accepted
    checkout/policy nor approves or vendors the resulting graph. Imported locks
    are compared with the complete parsed reproduced graph before publication.
    """
    import fcntl
    if args.scope == "cng-lifecycle":
        resolution_command("/toolchain/bin/cargo", args.operation, args.package, args.version, scope=args.scope)
        if args.exception is not None:
            raise Incomplete("CNG lifecycle resolution cannot use a registry exception.")
    if args.scope == "nts-ke-peer":
        resolution_command("/toolchain/bin/cargo", args.operation, args.package, args.version, scope=args.scope)
        if args.exception is not None:
            raise Incomplete("NTS-KE peer resolution requires ordinary policy without an exception.")
    environment = _load("cooldown_environment", ROOT / "scripts/check-environment.py")
    snapshot = _load("cooldown_snapshot", ROOT / "scripts/advisory_snapshot.py")
    candidate = args.candidate_root.expanduser().absolute()
    snapshot.regular_root(candidate)
    if (candidate == ROOT or candidate.is_relative_to(ROOT) or candidate.stat().st_uid != os.getuid()
            or candidate.stat().st_mode & 0o077):
        raise Incomplete("Resolution candidate must be a private external owned snapshot.")
    cargo_context = environment.require_cargo_context(candidate)
    output = args.output_dir.expanduser().absolute()
    quota = args.quota_root.expanduser().absolute()
    if (output.exists() or output.is_relative_to(ROOT) or output.is_relative_to(candidate)
            or candidate.is_relative_to(output) or output.is_relative_to(quota) or quota.is_relative_to(output)
            or candidate.is_relative_to(quota) or quota.is_relative_to(candidate)):
        raise Incomplete("Resolution inputs, quota and fresh output need separate custody.")
    output_parent = _output_parent(output, snapshot)
    tool_policy_bytes = read_input(ROOT / "policy/tool-manifest.json", MAX_RECORD_BYTES)
    policy = _strict_json(tool_policy_bytes)
    producer_inputs = {name: digest_input(ROOT / name, MAX_RECORD_BYTES) for name in (
        "scripts/dependency_cooldown.py", "scripts/check-environment.py", "scripts/advisory_snapshot.py",
        "tools/crypto-aes-siv-witness/fuzz/input_custody.py")}
    if args.scope in {"cng-lifecycle", "nts-ke-peer"}:
        producer_inputs[CNG_INPUT_OWNER] = digest_input(ROOT / CNG_INPUT_OWNER, MAX_RECORD_BYTES)
    version = policy["rust"]["channel"]
    if tuple(map(int, version.split("."))) < (1, 100, 0):
        raise Incomplete("Publication-age enforcement requires the admitted Cargo 1.100+ cohort.")
    toolchain = args.toolchain_dir.expanduser().resolve(strict=True)
    for name in ("cargo", "rustc"):
        _tool_digest(toolchain / "bin" / name, policy["rust"]["linux_binary_sha256"][name])
    original = snapshot.inventory(candidate)
    lock_name: str = resolution_lockfile(args.scope)
    if original.get(".cargo/config.toml") != cargo_context["config_sha256"]:
        raise Incomplete("Candidate configuration differs from its admitted ordinary context.")
    if any(part in {".git", "target", ".hg", ".svn"} for name in original for part in Path(name).parts):
        raise Incomplete("Resolution snapshot must omit repository metadata/build outputs.")
    if (".cargo/config.toml" not in original
            or any(name.endswith((".cargo/config", ".cargo/config.toml")) and name != ".cargo/config.toml" for name in original)):
        raise Incomplete("Resolution has an unreviewed legacy/nested Cargo configuration.")
    configuration_bytes: bytes = read_input(candidate / ".cargo/config.toml", MAX_CONFIGURATION_BYTES)
    environment.require_cargo_configuration(tomllib.loads(configuration_bytes.decode("utf-8")))
    if args.scope == "cng-lifecycle" and hashlib.sha256(configuration_bytes).hexdigest() != cargo_context["config_sha256"]:
        raise Incomplete("CNG lifecycle configuration changed before acquisition.")
    if (args.scope == "nts-ke-peer" and hashlib.sha256(configuration_bytes).hexdigest() != cargo_context["config_sha256"]):
        raise Incomplete("NTS-KE peer Cargo configuration changed before acquisition.")
    manifests = _manifest_context(candidate, original)
    baseline = None
    if args.operation == "initial":
        if args.scope != "standalone" or args.baseline_lock is not None or "Cargo.lock" in original:
            raise Incomplete("Initial resolution requires a new separately owned workspace without a lock.")
        baseline = b"version = 4\npackage = []\n"
    elif args.baseline_lock is None:
        raise Incomplete("Updates require the accepted baseline lock; never delete it for resolution.")
    else:
        baseline = snapshot.CUSTODY.read_file(args.baseline_lock, maximum=MAX_LOCK_BYTES)
    baseline_registry = registry_records(baseline)
    baseline_admission_sha256: str | None = None
    retained_exceptions: list[str] = []
    accepted_policy_bytes: bytes | None = None
    accepted_fixture_bytes: bytes | None = None
    accepted_fixture_manifest: bytes | None = None
    cng_owner: ModuleType | None = None
    peer_owner: ModuleType | None = None
    accepted_peer_inputs: dict[str, str] | None = None
    decision_bytes: bytes | None = (snapshot.CUSTODY.read_file(args.exception, maximum=MAX_RECORD_BYTES)
                                    if args.exception is not None else None)
    exception: object = _strict_json(decision_bytes) if decision_bytes is not None else None
    if args.scope == "service-fixture":
        fixture: ServiceFixtureCheckpoint = service_fixture_checkpoint(exception)
        if (hashlib.sha256(baseline).hexdigest() != fixture.lockfile_sha256
                or original.get(lock_name) != fixture.lockfile_sha256
                or canonical(baseline_registry) != fixture.registry_sha256
                or SERVICE_FIXTURE_MANIFEST not in manifests):
            raise Incomplete("Service fixture requires its exact retained nested baseline lock/manifest.")
        fixture_serde_update: bool = (
            type(exception) is dict and exception["decision_id"] == SERVICE_FIXTURE_SERDE_JSON_EXCEPTION
        )
        if exception is None or fixture_serde_update:
            accepted_fixture_bytes = read_input(ROOT / SERVICE_FIXTURE_LOCK, MAX_LOCK_BYTES)
            if accepted_fixture_bytes != baseline:
                raise Incomplete("Service fixture resolution must start at the current accepted lock.")
            accepted_fixture_manifest = read_input(ROOT / SERVICE_FIXTURE_MANIFEST, MAX_MANIFEST_BYTES)
            expected_manifest: str = (
                SERVICE_FIXTURE_SERDE_JSON_BASELINE_MANIFEST if fixture_serde_update else SERVICE_FIXTURE_CURRENT_MANIFEST
            )
            if hashlib.sha256(accepted_fixture_manifest).hexdigest() != expected_manifest:
                raise Incomplete("Service fixture resolution requires its exact accepted baseline manifest.")
        baseline_admission_sha256 = fixture.prior_resolution_sha256
        retained_exceptions = list(fixture.retained_decisions)
    if args.scope == "cng-lifecycle":
        cng_owner = _load("cooldown_cng_input_owner", ROOT / CNG_INPUT_OWNER)
        if (cng_owner.NTS_KE_PEER_WORKSPACE != CNG_WORKSPACE
                or digest_input(ROOT / CNG_INPUT_OWNER, MAX_RECORD_BYTES) != producer_inputs[CNG_INPUT_OWNER]
                or cng_owner.peer_inputs(ROOT / CNG_WORKSPACE) != CNG_BASELINE_INPUTS):
            raise Incomplete("CNG lifecycle requires its exact accepted standalone owner inputs.")
        if ({name: original.get((CNG_WORKSPACE / name).as_posix()) for name in CNG_BASELINE_INPUTS} != CNG_BASELINE_INPUTS
                or hashlib.sha256(baseline).hexdigest() != CNG_BASELINE_INPUTS["Cargo.lock"]
                or canonical(baseline_registry) != CNG_BASELINE_REGISTRY
                or canonical(manifests) != CNG_ROOT_MANIFESTS
                or original.get("Cargo.lock") != CNG_ROOT_LOCK
                or original.get(".cargo/config.toml") != CNG_ROOT_CONFIGURATION):
            raise Incomplete("CNG lifecycle requires its exact retained nested inputs and resolved root manifest context.")
    if args.scope == "nts-ke-peer":
        peer_owner = _nts_ke_peer_owner()
        if digest_input(ROOT / CNG_INPUT_OWNER, MAX_RECORD_BYTES) != producer_inputs[CNG_INPUT_OWNER]:
            raise Incomplete("NTS-KE peer input owner changed before acquisition.")
        accepted_peer_inputs = peer_owner.peer_inputs(ROOT / CNG_WORKSPACE)
        candidate_peer_inputs: dict[str, str] = peer_owner.peer_inputs(candidate / CNG_WORKSPACE)
        if (accepted_peer_inputs != NTS_KE_PEER_BASELINE_INPUTS
                or candidate_peer_inputs != accepted_peer_inputs
                or any(original.get((CNG_WORKSPACE / name).as_posix()) != digest
                       for name, digest in accepted_peer_inputs.items())
                or hashlib.sha256(baseline).hexdigest() != accepted_peer_inputs["Cargo.lock"]
                or canonical(baseline_registry) != CNG_BASELINE_REGISTRY):
            raise Incomplete("NTS-KE peer requires its exact retained nested lock, manifest and advisory policy.")
    if args.scope == "product":
        profile: str = "scripts/slint_dependency_profile.py"
        producer_inputs[profile] = digest_input(ROOT / profile, MAX_RECORD_BYTES)
        owner = _load("cooldown_current_policy_owner", ROOT / profile)
        accepted_policy_bytes = read_input(ROOT / "policy/ui-m0-dependencies.json", MAX_RECORD_BYTES)
        current = _strict_json(accepted_policy_bytes)
        owner.validate_policy(current)
        validate_root_admission(ROOT, current)
        baseline_admission_sha256 = canonical(current["cooldown_admission"])
        checkpoint = accepted_checkpoint(baseline_admission_sha256)
        if (hashlib.sha256(baseline).hexdigest() != current["lockfile_sha256"]
                or checkpoint["lockfile_sha256"] != current["lockfile_sha256"]
                or canonical(baseline_registry) != checkpoint["registry_sha256"]):
            raise Incomplete("Product resolution must start at the current accepted root checkpoint.")
        retained_exceptions = checkpoint["exception_decisions"]
    proposed = (snapshot.CUSTODY.read_file(args.proposed_lock, maximum=MAX_LOCK_BYTES)
                if args.proposed_lock is not None else None)
    if proposed is not None:
        lock_document(proposed)
    if args.scope == "cng-lifecycle":
        require_cng_local_lock(proposed)
    if args.scope == "nts-ke-peer":
        _require_nts_ke_peer_lock(proposed)
    command: list[str] = resolution_command("/toolchain/bin/cargo", args.operation, args.package, args.version, scope=args.scope)
    if exception is not None:
        exception = validate_exception(exception, scope=args.scope)
        if (args.operation != "precise" or args.package != exception["requested_package"]
                or args.version != exception["requested_version"]):
            raise Incomplete("Urgent receipt does not name this precise child invocation.")
        if exception["decision_id"] in (SERDE_JSON_EXCEPTION, SERVICE_FIXTURE_SERDE_JSON_EXCEPTION):
            selected_manifest: str = SERVICE_FIXTURE_MANIFEST if args.scope == "service-fixture" else SERDE_JSON_MANIFEST
            require_serde_json_proposal(
                hashlib.sha256(baseline).hexdigest(),
                hashlib.sha256(proposed).hexdigest() if proposed is not None else None,
                manifests.get(selected_manifest), scope=args.scope,
            )
    snapshot.regular_root(quota)
    descriptor = os.open(quota, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW | os.O_CLOEXEC)
    try:
        fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        capacity = snapshot.quota_root(quota)
        if snapshot.stamp(os.fstat(descriptor)) != snapshot.stamp(quota.lstat()):
            raise Incomplete("Acquisition root changed before resolution admission.")
        with tempfile.TemporaryDirectory(prefix="cooldown-", dir=quota) as temporary:
            work = Path(temporary)
            project = work / "project"
            project.mkdir(mode=0o700)
            snapshot.export(candidate, project, original)
            if args.operation != "initial":
                (project / lock_name).write_bytes(baseline)
            for name in ("cargo-home", "tmp"):
                (work / name).mkdir(mode=0o700)
            selected: dict[str, str] = resolution_environment("/toolchain", "/work/cargo-home", "/work/tmp", exception, scope=args.scope)
            started = datetime.now(timezone.utc).replace(microsecond=0)
            raw = snapshot.run(_sandbox(toolchain, work, selected, command), cwd=ROOT,
                               environment={"PATH": "/usr/bin:/bin", "LANG": "C.UTF-8"})
            finished = datetime.now(timezone.utc).replace(microsecond=0)
            environment.require_ok(raw)
            generated: bytes = snapshot.CUSTODY.read_file(project / lock_name, maximum=MAX_LOCK_BYTES)
            generated_document = require_reproduced_lock(generated, proposed)
            actual = snapshot.inventory(project)
            if {name: digest for name, digest in actual.items() if name != lock_name} != {name: digest for name, digest in original.items() if name != lock_name}:
                raise Incomplete("Resolution changed inputs outside its owned lockfile.")
            if args.scope == "nts-ke-peer" and actual.get(lock_name) != NTS_KE_PEER_PROPOSAL:
                raise Incomplete("NTS-KE peer did not reproduce the exact reviewed lock bytes.")
            metadata = snapshot.inventory(work / "cargo-home")
            if any(name.startswith(("registry/cache/", "registry/src/", "git/")) for name in metadata):
                raise Incomplete("Resolution acquired source/archive payloads instead of metadata only.")
            # Imported bytes are evidence of the proposal, never a replacement
            # for the actual reproduced lock accepted by the graph owner.
            candidate_lock = generated
            records = registry_records(candidate_lock)
            added = _ordered(set(_records(records)) - set(_records(baseline_registry)))
            removed = _ordered(set(_records(baseline_registry)) - set(_records(records)))
            record = {"scope": args.scope, "baseline_lockfile_sha256": hashlib.sha256(baseline).hexdigest(),
                "baseline_admission_sha256": baseline_admission_sha256, "retained_exception_decisions": retained_exceptions,
                "acquisition_filesystem": capacity,
                "baseline_registry_sha256": canonical(baseline_registry),
                "candidate_lockfile_sha256": hashlib.sha256(candidate_lock).hexdigest(),
                "candidate_graph_sha256": canonical(generated_document), "candidate_registry_sha256": canonical(records),
                "operation": args.operation, "package": args.package, "version": args.version,
                "started_utc": _stamp(started), "finished_utc": _stamp(finished), "cutoff_utc": _stamp(started - timedelta(days=14)),
                "cargo_sha256": _tool_digest(toolchain / "bin/cargo"),
                "configuration_sha256": original[".cargo/config.toml"], "manifests_sha256": manifests,
                "command": command, "exit_code": raw["exit_code"], "failure": raw["failure"],
                "added": added, "removed": removed, "publication": _publication(work / "cargo-home", added, snapshot),
                "exception": exception, "metadata_inventory_sha256": canonical(metadata), "result_sha256": canonical(raw),
                "generated_lockfile_sha256": hashlib.sha256(generated).hexdigest(),
                "proposed_lockfile_sha256": None if proposed is None else hashlib.sha256(proposed).hexdigest()}
            # Peer receipt readback independently loads the source owner; bind its
            # producer bytes before that read and again before publication.
            if (peer_owner is not None and digest_input(ROOT / CNG_INPUT_OWNER, MAX_RECORD_BYTES)
                    != producer_inputs[CNG_INPUT_OWNER]):
                raise Incomplete("NTS-KE peer input owner changed during acquisition.")
            readback: dict[str, bytes] = {}
            if args.scope in {"cng-lifecycle", "nts-ke-peer"}:
                readback = {"candidate_lock_bytes": candidate_lock, "candidate_configuration_bytes": configuration_bytes}
            validate_resolution(record, records, scope=args.scope,
                baseline_lock=hashlib.sha256(baseline).hexdigest(), baseline_registry=canonical(baseline_registry),
                **readback)
            if snapshot.inventory(candidate) != original or (args.baseline_lock is not None
                    and snapshot.CUSTODY.read_file(args.baseline_lock, maximum=MAX_LOCK_BYTES) != baseline):
                raise Incomplete("Resolution input baseline/source changed during acquisition.")
            if environment.require_cargo_context(candidate) != cargo_context:
                raise Incomplete("Ordinary Cargo context changed during resolution.")
            if args.proposed_lock is not None and snapshot.CUSTODY.read_file(args.proposed_lock, maximum=MAX_LOCK_BYTES) != proposed:
                raise Incomplete("Imported proposal changed during reproduction.")
            if (args.exception is not None
                    and snapshot.CUSTODY.read_file(args.exception, maximum=MAX_RECORD_BYTES) != decision_bytes):
                raise Incomplete("Cooldown decision changed during reproduction.")
            if (read_input(ROOT / "policy/tool-manifest.json", MAX_RECORD_BYTES) != tool_policy_bytes
                    or any(digest_input(ROOT / name, MAX_RECORD_BYTES) != digest for name, digest in producer_inputs.items())
                    or accepted_policy_bytes is not None and read_input(ROOT / "policy/ui-m0-dependencies.json", MAX_RECORD_BYTES) != accepted_policy_bytes
                    or accepted_fixture_bytes is not None and read_input(ROOT / SERVICE_FIXTURE_LOCK, MAX_LOCK_BYTES) != accepted_fixture_bytes
                    or accepted_fixture_manifest is not None
                    and read_input(ROOT / SERVICE_FIXTURE_MANIFEST, MAX_MANIFEST_BYTES) != accepted_fixture_manifest):
                raise Incomplete("Resolution producer/tool/accepted-policy inputs changed during acquisition.")
            if cng_owner is not None and cng_owner.peer_inputs(ROOT / CNG_WORKSPACE) != CNG_BASELINE_INPUTS:
                raise Incomplete("CNG lifecycle accepted standalone inputs changed during acquisition.")
            if peer_owner is not None and peer_owner.peer_inputs(ROOT / CNG_WORKSPACE) != accepted_peer_inputs:
                raise Incomplete("NTS-KE peer accepted inputs changed during acquisition.")
            if args.scope in {"product", "cng-lifecycle", "nts-ke-peer"}:
                if snapshot.inventory(project) != actual or snapshot.inventory(work / "cargo-home") != metadata:
                    raise Incomplete("The reproduced lock/source/metadata changed before publication.")
            for name in ("cargo", "rustc"):
                _tool_digest(toolchain / "bin" / name, policy["rust"]["linux_binary_sha256"][name])
            _publish(output, {"resolver-result.json": (json.dumps(raw, indent=2) + "\n").encode(),
                "Cargo.lock": candidate_lock,
                "cooldown-resolution.json": (json.dumps(record, indent=2) + "\n").encode()}, snapshot, output_parent)
            return record
    finally:
        os.close(descriptor)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate-root", type=Path, required=True)
    parser.add_argument("--baseline-lock", type=Path)
    parser.add_argument("--proposed-lock", type=Path)
    parser.add_argument("--quota-root", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--toolchain-dir", type=Path, required=True)
    parser.add_argument("--operation", choices=("precise", "workspace", "initial"), required=True)
    parser.add_argument("--scope", choices=("product", "standalone", "service-fixture", "cng-lifecycle", "nts-ke-peer"), default="product")
    parser.add_argument("--package")
    parser.add_argument("--version")
    parser.add_argument("--exception", type=Path)
    args = parser.parse_args(argv)
    try:
        record = resolve(args)
        print(json.dumps({"status": "resolved-not-approved", "scope": record["scope"],
            "candidate_lockfile_sha256": record["candidate_lockfile_sha256"],
            "added": len(record["added"]), "removed": len(record["removed"]),
            "exception_decision": None if record["exception"] is None else record["exception"]["decision_id"]}))
        return 0
    except (Incomplete, OSError, ValueError, KeyError, RuntimeError) as error:
        print("INCOMPLETE: cooldown resolution: " + str(error))
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
