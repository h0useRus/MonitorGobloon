# Monitor Gobloon, русский.
language-name = Русский

# Tray
tray-sleep-others = Усыпить остальные экраны
tray-wake-all = Разбудить все экраны
tray-settings = Настройки
tray-exit = Выход
tray-tooltip = { $on ->
    [one] { $on } экран включён
    [few] { $on } экрана включены
   *[other] { $on } экранов включено
}{ $asleep ->
    [0] {""}
   *[other] , спят: { $asleep }
}
toast-signal = Экран { $n } ({ $name }) работает ниже своих возможностей
signal-hz = Частота { $now } Гц, доступно { $best } Гц
signal-bits = Цвет { $now } бит, доступно { $best } бит
signal-subsampled = Цвет передаётся как { $format }: текст выглядит размыто. Для RGB нужна большая полоса: ниже частота или кабель получше

# Filter
filter-off = Без фильтра
filter-red = Красный
filter-warm = Тёплый
filter-strength = Сила фильтра
filter-desktop = Windows не дала фильтровать экраны по отдельности: фильтр действует на все экраны.
filter-hdr = Фильтр не окрашивает этот экран, пока включён HDR.

# Ports, inputs, presets
port-dp = DisplayPort
port-hdmi = HDMI
port-dvi = DVI
port-vga = VGA
port-usbc = USB-C
port-internal = Встроенный
port-other = Другой
screen-builtin = Встроенный экран
input-vga = VGA { $n }
input-dvi = DVI { $n }
input-composite = Композитный { $n }
input-svideo = S-Video { $n }
input-component = Компонентный { $n }
input-dp = DisplayPort { $n }
input-hdmi = HDMI { $n }
input-usbc = USB-C { $n }
input-other = Вход { $code }
preset-srgb = sRGB
preset-native = Родной
preset-kelvin = { $n } K
preset-user = Пользовательский { $n }
preset-other = Режим { $code }

# Panel
panel-sleep-others = Усыпить остальные экраны
panel-wake-all = Разбудить все экраны
panel-settings = Настройки
panel-back = Назад
panel-close = Закрыть
panel-no-screens = Экраны не найдены.
panel-no-tray = Monitor Gobloon не запущен. Запустите его, чтобы управлять экранами.
panel-start = Запустить Monitor Gobloon
panel-usage = Monitor Gobloon: { $mem } МБ · ЦП { $cpu } %
panel-usage-tip = Сколько использует приложение в трее (память и процессор за последнюю секунду). Эта панель занимает { $panel } МБ, пока открыта, и ничего после закрытия.
screen-main = Основной
screen-sleep = Усыпить
screen-wake = Разбудить
screen-awake = Включён
screen-idle = без дела { $time }
screen-idle-of = без дела { $time } из { $limit }
screen-asleep-black = Спит · чёрный экран
screen-asleep-standby = Спит · режим ожидания
screen-standby-in = ожидание через { $time }
screen-hdr = HDR
screen-sdr = SDR
screen-sdr-tip = У этого экрана нет HDR
screen-best = Включить лучший режим
screen-reading = Читаю настройки монитора…
screen-no-ddc = Этот экран не поддерживает DDC/CI: яркость, контраст, громкость и вход недоступны.
screen-brightness = Яркость
screen-contrast = Контраст
screen-volume = Громкость
screen-input = Вход
screen-color = Цвет
screen-sleep-options = Настройки сна
screen-when-asleep = Во сне
screen-standby = Ожидание
screen-standby-tip = Собственное энергосбережение монитора через DDC/CI. Некоторые мониторы при этом отключаются, и Windows переносит их окна.
screen-standby-none = Этот монитор не умеет уходить в ожидание через DDC/CI.
screen-black = Чёрный
screen-black-tip = Чёрный экран: монитор остаётся подключённым, окна никуда не переезжают.
screen-auto-sleep = Усыпить через
screen-black-to-standby = Чёрный, затем ожидание через
screen-use-filter = Применять фильтр
duration-off = Выкл.
duration-min = { $n } мин
duration-h = { $n } ч

# Settings
settings-hotkeys = Горячие клавиши
settings-general = Общие
settings-press = Нажмите клавиши…
settings-none = Нет
settings-hotkeys-help = Нажмите на сочетание и введите новое. Esc отменяет, Backspace очищает.
settings-taken = Эти клавиши заняты другой программой.
hotkey-sleep = Усыпить или разбудить экран { $n }
hotkey-sleep-others = Усыпить остальные экраны
hotkey-wake-all = Разбудить все экраны
hotkey-filter = Фильтр: выкл., красный, тёплый
hotkey-hdr = HDR на экране с указателем
hotkey-brighter = Ярче на экране с указателем
hotkey-dimmer = Темнее на экране с указателем
settings-autostart = Запускать вместе с Windows
settings-click-wakes = Будить чёрный экран щелчком
settings-hide-cursor = Скрывать указатель на чёрном экране
settings-fullscreen = Полноэкранная игра или видео считаются работой
settings-signal = Проверять сигнал каждого экрана
settings-signal-toast = Сообщать, когда экран работает ниже своих возможностей
settings-theme = Тема
theme-system = Как в системе
theme-light = Светлая
theme-dark = Тёмная
settings-language = Язык
settings-filter = Цветовой фильтр (есть и в меню трея)
settings-language-system = Язык Windows
settings-version = Версия { $version }
