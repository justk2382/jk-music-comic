@echo off
chcp 65001 >nul
cd /d "%~dp0"
tasklist /fi "imagename eq justk-rs.exe" 2>nul | find /i "justk-rs.exe" >nul && (echo Dang tat app justk-rs dang chay de build... & taskkill /f /im justk-rs.exe >nul 2>nul & timeout /t 1 /nobreak >nul)
where cargo >nul 2>nul || (echo Chua cai Rust hoac chua mo lai may. Cai tu rustup.rs roi chay lai. & pause & exit /b)
set CARGO_NET_RETRY=1
set CARGO_HTTP_CHECK_REVOKE=false
echo Dang build (lan dau mat vai phut)...
cargo build --release
if not errorlevel 1 goto ok
echo Mang chinh loi, thu may chu du phong 1...
cargo build --release --config "source.crates-io.replace-with='m1'" --config "source.m1.registry='sparse+https://rsproxy.cn/index/'"
if not errorlevel 1 goto ok
echo Thu may chu du phong 2...
cargo build --release --config "source.crates-io.replace-with='m2'" --config "source.m2.registry='sparse+https://mirrors.ustc.edu.cn/crates.io-index/'"
if not errorlevel 1 goto ok
echo LOI: neu la loi mang thi doi DNS 1.1.1.1 / 8.8.8.8; neu la loi bien dich thi chep loi o tren gui Claude
pause
exit /b
:ok
if exist target\release\justk-rs.exe (echo XONG: target\release\justk-rs.exe) else (echo XONG)
pause
