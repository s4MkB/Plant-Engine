#!/usr/bin/env bash
# Acquisition harness only; all model inspection is performed by Rust.
# Do not publish third-party binary files or internal model contents.
set -euo pipefail
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
report="$PWD/target/public-corpus-reports"
mkdir -p "$report"
probe="$PWD/crates/planta-native-probe/target/debug/planta-native-probe"
engine="$PWD/target/debug/planta"
printf 'sample\tstatus\tbytes\tsha256\n' > "$report/acquisition.tsv"
printf 'sample\treader\tresult\n' > "$report/analysis.tsv"
download(){
  local id="$1" url="$2" file="$3"
  if curl --fail --location --proto '=https' --proto-redir '=https' --max-time 180 --max-filesize 268435456 --retry 1 --silent --show-error "$url" -o "$file" && test -s "$file"; then
    printf '%s\tdownloaded\t%s\t%s\n' "$id" "$(wc -c < "$file")" "$(sha256sum "$file" | cut -d' ' -f1)" >> "$report/acquisition.tsv"
    return 0
  fi
  rm -f "$file"
  printf '%s\tfailed\t0\t-\n' "$id" >> "$report/acquisition.tsv"
  return 1
}
analyse(){
  local id="$1" kind="$2" file="$3"
  local result
  # Retain only exit status, file size and digest in public artifacts;
  # full proprietary model metadata remains in the ephemeral runner.
  if timeout 180 "$engine" codec-lab inspect "$file" > "$root/$id.inspect.json" 2>"$root/$id.err" && ! grep -q '"familia_aparente": "desconhecida"' "$root/$id.inspect.json"; then
    printf '%s\tsignature\tok\n' "$id" >> "$report/analysis.tsv"
  else printf '%s\tsignature\tfailed_or_limit\n' "$id" >> "$report/analysis.tsv"; fi
  case "$kind" in
    pln|rvt)
      if timeout 180 "$probe" "$kind" "$file" > "$root/$id.reader.json" 2>"$root/$id.reader.err"; then result=ok; else result=failed_or_limit; fi
      printf '%s\t%s\t%s\n' "$id" "$kind" "$result" >> "$report/analysis.tsv"
      ;;
    cyp)
      if timeout 180 "$probe" cyp-inspect "$file" > "$root/$id.container.json" 2>"$root/$id.container.err"; then result=decoded_envelope; else result=unrecognized_or_limit; fi
      printf '%s\tcontainer\t%s\n' "$id" "$result" >> "$report/analysis.tsv"
      ;;
  esac
}
# Read archive entries to stdout only. No arbitrary archive paths are created.
# Restrict filenames, cap extracted size and limit number of selected entries.
extract_models(){
  local id="$1" archive="$2" kind="$3" tool="$4" name out n=0
  local list="$root/$id.list"
  if [[ "$tool" == zip ]]; then
    timeout 30 unzip -Z1 "$archive" > "$list" || return 0
  else
    timeout 30 7z l -slt "$archive" | sed -n 's/^Path = //p' > "$list" || return 0
  fi
  while IFS= read -r name; do
    [[ "${name,,}" == *."$kind" ]] || continue
    [[ "$name" != __MACOSX/* && "${name##*/}" != ._* ]] || continue
    [[ "$name" =~ ^[[:alnum:]_./\ \(\)-]+$ && "$name" != /* && "$name" != -* && "$name" != *..* ]] || continue
    n=$((n+1)); [[ "$n" -le 4 ]] || break
    out="$root/$id-$n.$kind"
    if (
      ulimit -f 131072
      if [[ "$tool" == zip ]]; then timeout 90 unzip -p "$archive" "$name"
      else timeout 90 7z x -so -y "$archive" "$name"; fi
    ) > "$out" 2>"$root/extract.err" && test -s "$out"; then
      printf '%s\textracted\t%s\t%s\n' "$id-$n" "$(wc -c < "$out")" "$(sha256sum "$out" | cut -d' ' -f1)" >> "$report/acquisition.tsv"
      analyse "$id-$n" "$kind" "$out"
    else
      printf '%s\textraction_failed\t0\t-\n' "$id-$n" >> "$report/acquisition.tsv"
    fi
    rm -f "$out"
  done < "$list"
  if [[ "$n" -eq 0 ]]; then printf '%s\tno_matching_member\t0\t-\n' "$id" >> "$report/acquisition.tsv"; fi
}
if download ac28 'https://sampledata.twindo.com/hubfs/Backcountry%20-%20Archicad%20INT.zip?hsLang=en' "$root/ac28.zip"; then extract_models ac28 "$root/ac28.zip" pln zip; fi
if download rvt2024-arq 'https://revit.downloads.autodesk.com/download/2024RVT_RTM/Docs/InProd/racbasicsampleproject.rvt' "$root/arq.rvt"; then analyse rvt2024-arq rvt "$root/arq.rvt"; fi
if download rvt2024-est 'https://revit.downloads.autodesk.com/download/2024RVT_RTM/Docs/InProd/rstbasicsampleproject.rvt' "$root/est.rvt"; then analyse rvt2024-est rvt "$root/est.rvt"; fi
if download cype-ifcbuilder-house 'https://info.cype.com/wp-content/uploads/2024/08/Demo-IFC-Builder-Single-family-house.rar' "$root/cype.rar"; then extract_models cype-ifcbuilder-house "$root/cype.rar" cyp rar; fi
# Discover CYPECAD training download links; no automatic crawl or execution.
if download cypecad-training-page 'https://www.topinformatica.pt/manual/analise-estrutural/cypecad' "$root/top.html"; then
  grep -Eoi 'href="[^"]+\.(zip|rar|cyp)(\?[^"]*)?"' "$root/top.html" | head -n 40 > "$report/cypecad-links.txt" || true
fi
cat "$report/acquisition.tsv" "$report/analysis.tsv"
