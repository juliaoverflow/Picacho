#!/usr/bin/env python3
"""Sets up (or brings up to date) Picacho's translation project on Weblate.

  weblate.py                 prints the requests it would make (no network)
  weblate.py --apply         makes them: needs WEBLATE_TOKEN (a project
                             admin's API key, from Weblate's profile page)

  --url URL                  the Weblate server's API (default: Hosted
                             Weblate, https://hosted.weblate.org/api/)
  --project SLUG             the project's slug (default: picacho)

What it sets up, idempotently (whatever already exists is updated, not
duplicated), as docs/TRANSLATING.md describes:

  - the project, with its instructions linking to docs/TRANSLATING.md;
  - one component, `app`, translating locales/<code>/app.ftl from
    locales/en/app.ftl in this repository's `dev` branch, which owns the
    repository: it pulls `dev` and offers its translations back as GitHub
    pull requests (from Weblate's own fork) into `dev`, where CI checks
    them like any other;
  - on it, the component discovery add-on, which makes every other
    locales/en/<name>.ftl (and store/listing.ftl) a component of its own
    sharing that repository, and keeps the list in step as files come and go;
  - the add-ons that keep the files tidy: cleanup (drops messages English
    no longer has, so `coverage.py --check` passes) and squashing each
    language's commits into one.

Weblate reads and writes Fluent itself (file format `fluent`, monolingual:
locales/en is the template). New languages are added here, not on Weblate:
the app builds each language in (src/i18n/catalog.rs), so a language
Weblate made on its own would fail CI.
"""
import argparse
import json
import os
import sys
import urllib.error
import urllib.request

REPOSITORY = "https://github.com/pinaltech/Picacho.git"
PUSH = "git@github.com:pinaltech/Picacho.git"
BRANCH = "dev"
DOCS = "https://github.com/pinaltech/Picacho/blob/dev/docs/TRANSLATING.md"

# The first component; the others share its repository (weblate://).
COMPONENT = {
    "name": "App",
    "slug": "app",
    "vcs": "github",
    "repo": REPOSITORY,
    "push": PUSH,
    "branch": BRANCH,
    "push_branch": "",
    "filemask": "locales/*/app.ftl",
    "template": "locales/en/app.ftl",
    "new_base": "locales/en/app.ftl",
    "file_format": "fluent",
    # Picacho decides which languages it has (catalog.rs).
    "new_lang": "contact",
    "edit_template": False,
    "manage_units": False,
    "language_code_style": "bcp",
    "license": "MIT",
    "agreement": "",
    "commit_message": "l10n({{ language_code }}): {{ component_name }} from Weblate\n\n"
    "Translated {{ stats.translated_percent }}% of {{ stats.all }} messages.",
    "add_message": "l10n({{ language_code }}): start {{ component_name }}",
    "delete_message": "l10n({{ language_code }}): remove {{ component_name }}",
    "merge_message": "l10n: merge Weblate's {{ component_name }}",
    "addon_message": "l10n: {{ addon_name }} in {{ component_name }}",
    "pull_message": "Translations from Weblate\n\n"
    "Translations of {{ project_name }} from {{ site_url }}.\n"
    "CI (scripts/l10n/coverage.py --check and cargo test i18n::) checks them.",
    # Weblate's own Fluent checks warn translators as they type; CI is what
    # refuses (variables, variant keys and syntax: src/i18n/tests.rs).
    "check_flags": "",
    "push_on_commit": True,
    "commit_pending_age": 24,
    "auto_lock_error": True,
}

ADDONS = [
    {
        "name": "weblate.discovery.discovery",
        "configuration": {
            # locales/<language>/<component>.ftl and locales/<language>/store/listing.ftl
            "match": r"locales/(?P<language>[^/]+)/(?P<component>(?:store/)?[^/]+)\.ftl",
            "file_format": "fluent",
            "name_template": "{{ component|title|replace('-', ' ')|replace('/', ': ') }}",
            "base_file_template": "locales/en/{{ component }}.ftl",
            "new_base_template": "locales/en/{{ component }}.ftl",
            "language_regex": "^(?!en$)[^.]+$",
            "copy_addons": True,
            "remove": True,
        },
    },
    {"name": "weblate.cleanup.generic", "configuration": {}},
    {"name": "weblate.git.squash", "configuration": {"squash": "language", "append_trailers": True}},
]

PROJECT = {
    "name": "Picacho",
    "slug": "picacho",
    "web": "https://github.com/pinaltech/Picacho",
    "instructions": DOCS,
    "set_language_team": True,
    "translation_review": False,
    "source_review": False,
}


class Weblate:
    def __init__(self, url, token, apply):
        self.url = url.rstrip("/") + "/"
        self.token = token
        self.apply = apply

    def request(self, method, path, body=None):
        url = path if path.startswith("http") else self.url + path.lstrip("/")
        if not self.apply and method != "GET":
            print(f"{method} {url}")
            if body is not None:
                print(json.dumps(body, indent=2, ensure_ascii=False))
            return {}
        if not self.apply:
            return None
        data = None if body is None else json.dumps(body).encode()
        req = urllib.request.Request(url, data=data, method=method)
        req.add_header("Authorization", f"Token {self.token}")
        req.add_header("Accept", "application/json")
        req.add_header("User-Agent", "picacho-l10n-setup")
        if data is not None:
            req.add_header("Content-Type", "application/json")
        try:
            with urllib.request.urlopen(req, timeout=60) as response:
                text = response.read()
        except urllib.error.HTTPError as e:
            if method == "GET" and e.code == 404:
                return None
            raise SystemExit(f"{method} {url}: {e.code} {e.read().decode(errors='replace')}")
        return json.loads(text) if text else {}

    def ensure(self, collection, item, body):
        """Creates `body` in `collection`, or updates `item` to it."""
        found = self.request("GET", item)
        if found is None:
            return self.request("POST", collection, body)
        changes = {k: v for k, v in body.items() if found.get(k) != v}
        if changes:
            return self.request("PATCH", item, changes)
        print(f"up to date: {item}")
        return found

    def addons(self, component):
        """The add-ons a component has: name -> its URL."""
        found = self.request("GET", component + "addons/") if self.apply else None
        if not found:
            return {}
        return {a["name"]: a["url"] for a in found.get("results", [])}


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--apply", action="store_true")
    parser.add_argument("--url", default="https://hosted.weblate.org/api/")
    parser.add_argument("--project", default=PROJECT["slug"])
    args = parser.parse_args(argv[1:])
    token = os.environ.get("WEBLATE_TOKEN", "")
    if args.apply and not token:
        raise SystemExit("--apply needs WEBLATE_TOKEN")
    if not args.apply:
        print("# Dry run: the requests --apply would make (where nothing exists yet).\n")

    weblate = Weblate(args.url, token, args.apply)
    project = dict(PROJECT, slug=args.project)
    weblate.ensure("projects/", f"projects/{args.project}/", project)
    component = f"components/{args.project}/{COMPONENT['slug']}/"
    weblate.ensure(f"projects/{args.project}/components/", component, COMPONENT)
    have = weblate.addons(component)
    for addon in ADDONS:
        if addon["name"] in have:
            weblate.request("PATCH", have[addon["name"]], {"configuration": addon["configuration"]})
        else:
            weblate.request("POST", component + "addons/", addon)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
