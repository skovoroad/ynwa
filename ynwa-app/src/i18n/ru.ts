export const ru = {
  home: {
    myTeams: 'Мои команды',
    match: 'Матч',
    howToPlay: 'Как играть',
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
