zephyr_library()
zephyr_library_sources(pinmux.c)
zephyr_library_include_directories(${ZEPHYR_BASE}/drivers)
zephyr_library_sources_ifdef(CONFIG_BT_CTLR_ASSERT_HANDLER bt_ctlr_assert.c)
