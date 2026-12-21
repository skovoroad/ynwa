export const ru = {
  home: {
    myTeams: 'Мои команды',
    match: 'Матч',
    howToPlay: 'Как играть',
  },
  matchSetup: {
    title: 'Настройка матча',
    closeLabel: 'Закрыть',
    homeLabel: 'Хозяева',
    awayLabel: 'Гости',
    searchHomeLabel: 'Поиск команды среди хозяев',
    searchAwayLabel: 'Поиск команды среди гостей',
    searchPlaceholder: 'Поиск команды...',
    swapLabel: 'Поменять стороны',
    startMatch: 'Начать матч',
    cancel: 'Отмена',
    noTeams: 'Нет доступных команд',
    noSearchResults: 'Команды не найдены',
    errors: {
      STORAGE_ERROR: 'Не удалось загрузить команды: ошибка хранилища.',
      NOT_IMPLEMENTED: 'Загрузка команд пока не реализована.',
      unknown: 'Не удалось загрузить команды. Попробуйте снова.',
    },
  },
  howToPlay: {
    title: 'Как играть',
    prevLabel: 'Предыдущий кадр',
    nextLabel: 'Следующий кадр',
    closeLabel: 'Закрыть',
    confirm: 'Понятно',
    dotsLabel: 'Кадры подсказки',
    frameLabel: (index: number) => `Кадр ${index}`,
    slides: [
      {
        kicker: 'Общий цикл',
        headline: 'Создай команду → настрой команду → запускай матч!',
      },
      {
        kicker: 'Настройка команды',
        headline: 'Настрой расстановку команды',
      },
      {
        kicker: 'Настройка команды',
        headline: 'Дай задания игрокам',
      },
      {
        kicker: 'Матч',
        headline: 'Запускай матч!',
      },
    ],
  },
};
