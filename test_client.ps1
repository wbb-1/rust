# 质数服务测试客户端
# PowerShell脚本用于测试质数服务

$baseUrl = "http://localhost:3000"

Write-Host "=== 质数服务测试客户端 ===" -ForegroundColor Cyan
Write-Host ""

function Test-Endpoint {
    param($url, $description)
    Write-Host "测试: $description" -ForegroundColor Yellow
    try {
        $response = Invoke-WebRequest -Uri $url -UseBasicParsing
        $content = $response.Content | ConvertFrom-Json | ConvertTo-Json -Depth 10
        Write-Host $content -ForegroundColor Green
    } catch {
        Write-Host "错误: $_" -ForegroundColor Red
    }
    Write-Host ""
}

# 测试 1: 服务信息
Test-Endpoint "$baseUrl/" "服务信息"

# 测试 2: 健康检查
Test-Endpoint "$baseUrl/health" "健康检查"

# 测试 3: 检查小质数
Write-Host "=== 测试质数检查 ===" -ForegroundColor Cyan
$testNumbers = @(2, 3, 4, 5, 17, 97, 100, 101)
foreach ($n in $testNumbers) {
    Test-Endpoint "$baseUrl/check?n=$n" "$n 是质数吗?"
}

# 测试 4: 查找下一个质数
Write-Host "=== 测试下一个质数 ===" -ForegroundColor Cyan
$testInputs = @(10, 100, 1000, 10000)
foreach ($n in $testInputs) {
    Test-Endpoint "$baseUrl/next?n=$n" "$n 之后的下一个质数"
}

# 测试 5: 大数字测试
Write-Host "=== 测试大数字 ===" -ForegroundColor Cyan
Test-Endpoint "$baseUrl/check?n=982451653" "大质数检查"
Test-Endpoint "$baseUrl/next?n=1000000" "1,000,000之后的下一个质数"

# 测试 6: 统计信息
Write-Host "=== 服务统计信息 ===" -ForegroundColor Cyan
Test-Endpoint "$baseUrl/stats" "当前统计信息"

# 测试 7: 并发请求
Write-Host "=== 测试并发请求 ===" -ForegroundColor Cyan
Write-Host "发送20个并发请求..." -ForegroundColor Yellow

$jobs = 1..20 | ForEach-Object {
    $n = Get-Random -Minimum 100 -Maximum 10000
    Start-Job -ScriptBlock {
        param($url, $num)
        Invoke-WebRequest -Uri "$url/check?n=$num" -UseBasicParsing
    } -ArgumentList $baseUrl, $n
}

$jobs | Wait-Job | Receive-Job | Out-Null
$jobs | Remove-Job

Write-Host "并发请求完成!" -ForegroundColor Green
Write-Host ""

# 最终统计信息
Test-Endpoint "$baseUrl/stats" "负载后的最终统计信息"

Write-Host "=== 测试完成 ===" -ForegroundColor Cyan