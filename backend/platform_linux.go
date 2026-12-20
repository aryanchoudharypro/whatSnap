package main

import (
	"errors"
	"net"
	"net/url"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
)

// protectForUser returns the key as it is: Linux has no DPAPI. The key file and
// its folder are readable by this user only (see writeKeyFile), and the app
// lock still encrypts the key with the password.
func protectForUser(data []byte) ([]byte, error) { return data, nil }

func unprotectForUser(data []byte) ([]byte, error) {
	if len(data) == 0 {
		return nil, errors.New("empty protected key")
	}
	return data, nil
}

func openFileInOS(path string) error {
	cmd := exec.Command("xdg-open", path)
	if err := cmd.Start(); err != nil {
		return err
	}
	go cmd.Wait()
	return nil
}

// copyFilesToClipboard puts the files on the clipboard as file managers do.
func copyFilesToClipboard(paths []string) error {
	var uris strings.Builder
	for _, p := range paths {
		abs, err := filepath.Abs(p)
		if err != nil {
			return err
		}
		uris.WriteString((&url.URL{Scheme: "file", Path: abs}).String() + "\r\n")
	}
	name, args := "xclip", []string{"-selection", "clipboard", "-t", "text/uri-list"}
	if os.Getenv("WAYLAND_DISPLAY") != "" {
		name, args = "wl-copy", []string{"--type", "text/uri-list"}
	}
	cmd := exec.Command(name, args...)
	cmd.Stdin = strings.NewReader(uris.String())
	return cmd.Run()
}

// installedWebViewMajor is for Windows, where the app has a WebView2 to match.
func installedWebViewMajor() int { return 0 }

// preferredLanguage is the user's display language, like "en-GB", or "".
func preferredLanguage() string {
	for _, name := range []string{"LC_ALL", "LC_MESSAGES", "LANG"} {
		if value := os.Getenv(name); value != "" {
			language, _, _ := strings.Cut(value, ".")
			language, _, _ = strings.Cut(language, "@")
			if language == "C" || language == "POSIX" {
				return ""
			}
			return strings.ReplaceAll(language, "_", "-")
		}
	}
	return ""
}

// waitForAddressChange blocks until this computer's network addresses change.
func waitForAddressChange() error {
	fd, err := syscall.Socket(syscall.AF_NETLINK, syscall.SOCK_RAW|syscall.SOCK_CLOEXEC, syscall.NETLINK_ROUTE)
	if err != nil {
		return err
	}
	defer syscall.Close(fd)
	const rtmgrpIPv4Address, rtmgrpIPv6Address = 0x10, 0x100
	if err := syscall.Bind(fd, &syscall.SockaddrNetlink{Family: syscall.AF_NETLINK, Groups: rtmgrpIPv4Address | rtmgrpIPv6Address}); err != nil {
		return err
	}
	buf := make([]byte, 4096)
	for {
		_, _, err := syscall.Recvfrom(fd, buf, 0)
		if err == syscall.EINTR {
			continue
		}
		// Too many changes to keep up with is still a change.
		if err == syscall.ENOBUFS {
			return nil
		}
		return err
	}
}

// listenIPC opens the Unix socket the app connects to, for this user only.
func listenIPC(path string) (net.Listener, error) {
	if err := os.Remove(path); err != nil && !errors.Is(err, os.ErrNotExist) {
		return nil, err
	}
	old := syscall.Umask(0o177)
	defer syscall.Umask(old)
	return net.Listen("unix", path)
}
