#!/usr/bin/env bash
set -euo pipefail

: "${SOURCE_REPO:?}" "${RELEASE_TAG:?}" "${GH_TOKEN:?}"
[[ $SOURCE_REPO =~ ^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$ && $RELEASE_TAG =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo 'Invalid repository or release tag' >&2
  exit 1
}
owner=${SOURCE_REPO%%/*}
version=${RELEASE_TAG#v}
archive="dist/express-todo-$RELEASE_TAG-macos-aarch64.zip"
checksum=$(sha256sum "$archive" | cut -d ' ' -f 1)
endpoint="repos/$owner/homebrew-tap/contents/Casks/express-todo.rb"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

cat > "$work/cask.rb" <<CASK
cask "express-todo" do
  version "$version"
  sha256 "$checksum"
  url "https://github.com/$SOURCE_REPO/releases/download/v#{version}/express-todo-v#{version}-macos-aarch64.zip"
  name "Express Todo"
  desc "Todoist quick-add dialog"
  homepage "https://github.com/$SOURCE_REPO"
  depends_on arch: :arm64
  depends_on macos: :tahoe
  app "Express Todo.app"
end
CASK

# A missing cask is normal for the first release. Other API errors must fail.
status=$(curl --silent --show-error --output "$work/response.json" --write-out '%{http_code}' \
  -H "Authorization: Bearer $GH_TOKEN" -H 'Accept: application/vnd.github+json' \
  -H 'X-GitHub-Api-Version: 2022-11-28' "https://api.github.com/$endpoint")
case "$status" in
  200) sha=$(jq -er '.sha' "$work/response.json") ;;
  404) sha='' ;;
  *) echo "Failed to read Homebrew cask (HTTP $status)" >&2; exit 1 ;;
esac
encoded=$(base64 < "$work/cask.rb" | tr -d '\n')
jq -n --arg message "Update express-todo to $version" --arg content "$encoded" --arg sha "$sha" \
  '{message: $message, content: $content} + (if $sha == "" then {} else {sha: $sha} end)' > "$work/payload.json"
gh api --method PUT "$endpoint" --input "$work/payload.json" > /dev/null
printf 'Updated %s/homebrew-tap for %s\n' "$owner" "$RELEASE_TAG"
