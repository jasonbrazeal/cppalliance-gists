# Replace the paperflow submodule in wg21-website

## Now

paperflow is a submodule at vendor/paperflow. requirements.txt installs paperflow's Python packages from it, the Dockerfile compiles paperweight from it (about 13 minutes on every deploy), and CI reads commit info from it.

## Problem

Every paperflow change the website needs takes two PRs in order: merge paperflow, then move the submodule pointer in the website. The website PR can't build until then.

## Changes

paperflow: releases already attach a paperweight tarball, which the website ignores. Also publish it as an image, ghcr.io/cppalliance/wg21-paperflow-paperweight:<tag>, for the website to use.

wg21-website:
- requirements.txt: replace the editable installs with git pins at one sha (paperstore, mailing, tomd, pipeline, agora, cli). Drop assay, which is unused.
- Dockerfile: copy paperweight from the image instead of compiling it, and install requirements with a GitHub token build secret, since paperflow is private.
- CI: pass PROMOTE_PAT as that secret, and read PAPERWEIGHT_COMMIT and the runvil rev from requirements.txt and the image.
- Remove vendor/paperflow from .gitmodules, and update bump-vendor-submodules.yml and the docs.

## End state

No submodule. Updating paperflow means editing one sha and one image tag in the website, which is a readable diff. There's no Rust compile in the website build.

## Trade-off

paperweight changes need a paperflow release before the website can use them, and every build needs the GitHub token.
