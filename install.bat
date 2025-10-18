ECHO "Installing wl.exe..."

cargo build --release

IF NOT EXIST %USERPROFILE%\wl mkdir %USERPROFILE%\wl
IF NOT EXIST %USERPROFILE%\wl\config.txt COPY config.txt %USERPROFILE%\wl\
COPY target\release\wl.exe %USERPROFILE%\wl\
