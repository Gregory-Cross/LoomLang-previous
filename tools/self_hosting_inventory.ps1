param(
    [int]$Top = 20
)

$ErrorActionPreference = "Stop"

$files = rg --files -g '*.rs' -g '*.loom'
$rows = foreach ($file in $files) {
    $lines = (Get-Content -LiteralPath $file | Measure-Object -Line).Lines
    [pscustomobject]@{
        File = $file
        Lines = $lines
    }
}

[pscustomobject]@{
    SourceFiles = $rows.Count
    SourceLines = ($rows | Measure-Object Lines -Sum).Sum
    RustFiles = ($rows | Where-Object File -Like '*.rs').Count
    LoomFiles = ($rows | Where-Object File -Like '*.loom').Count
} | Format-List

$rows |
    Sort-Object Lines -Descending |
    Select-Object -First $Top |
    Format-Table -AutoSize

