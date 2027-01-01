#!/usr/bin/env bash
# Prints the feed in which Sparkle looks for updates:
#   mac/appcast.sh <version> <disk image> <file with the secret key> <file with the notes> [address of the image]
set -euo pipefail
version=$1 image=$2 key=$3 notes=$4
name=$(basename "$image")
address=${5:-https://github.com/ferrichrome/cartlift/releases/download/v$version/$name}
openssl=${OPENSSL:-openssl}
signature=$("$openssl" pkeyutl -sign -rawin -inkey "$key" -in "$image" | base64 | tr -d '\n')
size=$(wc -c < "$image" | tr -d ' ')
# The only thing that would end the notes too early.
text=$(sed 's/]]>/]] >/g' "$notes")
cat <<XML
<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Cartlift</title>
    <item>
      <title>Cartlift $version</title>
      <link>https://github.com/ferrichrome/cartlift/releases/tag/v$version</link>
      <pubDate>$(LC_ALL=C date -u "+%a, %d %b %Y %H:%M:%S +0000")</pubDate>
      <sparkle:version>${version/-beta./b}</sparkle:version>
      <sparkle:shortVersionString>$version</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>15.0</sparkle:minimumSystemVersion>
      <description sparkle:format="markdown"><![CDATA[
$text
]]></description>
      <enclosure url="$address" length="$size" type="application/octet-stream" sparkle:edSignature="$signature"/>
    </item>
  </channel>
</rss>
XML
