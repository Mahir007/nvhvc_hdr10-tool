#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
set -eu
sha=$(git rev-parse --short=7 HEAD)
case ${1:-} in
'') version=0.0.0-dev+$sha ;;
*-*) version=$1+$sha ;;
*) version=$1 ;;
esac
case $version in
*-rc.*) profile=release dir=release ;;
*-*) profile=dev dir=debug ;;
*) profile=release dir=release ;;
esac
echo "VERSION=$version"
echo "PROFILE=$profile"
echo "PROFILE_DIR=$dir"
echo "SOURCE_DATE_EPOCH=$(git log -1 --format=%ct)"
