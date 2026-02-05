var createChoice = function (comp, size) {
  return new Choices(comp, {
    shouldSort: false,
    searchEnabled: false,

    classNames: {
      containerOuter: ["choices"],
      containerInner: ["choices__inner"],
      input: ["choices__input"],
      inputCloned: ["choices__input--cloned"],
      list: ["choices__list"],
      listItems: ["choices__list--multiple"],
      listSingle: ["choices__list--single"],
      listDropdown: ["choices__list--dropdown"],
      item: ["choices__item"],
      itemSelectable: ["choices__item--selectable"],
      itemDisabled: ["choices__item--disabled"],
      itemChoice: ["choices__item--choice"],
      description: ["choices__description"],
      placeholder: ["choices__placeholder"],
      group: ["choices__group"],
      groupHeading: ["choices__heading"],
      button: ["choices__button"],
      activeState: ["is-active"],
      focusState: ["is-focused"],
      openState: ["is-open"],
      disabledState: ["is-disabled"],
      highlightedState: ["is-highlighted"],
      selectedState: ["is-selected"],
      flippedState: ["is-flipped"],
      loadingState: ["is-loading"],
      notice: ["choices__notice"],
      addChoice: ["choices__item--selectable", "add-choice"],
      noResults: ["has-no-results"],
      noChoices: ["has-no-choices"],
    },
  });
};

var createChoiceWithFetch = function (comp, url, excluding = []) {
  let choices = new Choices(comp, {
    shouldSort: false,
    searchEnabled: true,
    searchChoices: false,

    classNames: {
      containerOuter: ["choices"],
      containerInner: ["choices__inner"],
      input: ["choices__input"],
      inputCloned: ["choices__input--cloned"],
      list: ["choices__list"],
      listItems: ["choices__list--multiple"],
      listSingle: ["choices__list--single"],
      listDropdown: ["choices__list--dropdown"],
      item: ["choices__item"],
      itemSelectable: ["choices__item--selectable"],
      itemDisabled: ["choices__item--disabled"],
      itemChoice: ["choices__item--choice"],
      description: ["choices__description"],
      placeholder: ["choices__placeholder"],
      group: ["choices__group"],
      groupHeading: ["choices__heading"],
      button: ["choices__button"],
      activeState: ["is-active"],
      focusState: ["is-focused"],
      openState: ["is-open"],
      disabledState: ["is-disabled"],
      highlightedState: ["is-highlighted"],
      selectedState: ["is-selected"],
      flippedState: ["is-flipped"],
      loadingState: ["is-loading"],
      notice: ["choices__notice"],
      addChoice: ["choices__item--selectable", "add-choice"],
      noResults: ["has-no-results"],
      noChoices: ["has-no-choices"],
    },
  });

  let timeout = null;

  choices.setChoices(
    async () => {
      let result = await fetch(url).then((item) => item.json());
      return result;
    },
    "value",
    "label",
    true,
  );

  choices.passedElement.element.addEventListener("search", (event) => {
    if (timeout) {
      clearTimeout(timeout);
    }
    let { value } = event.detail;
    timeout = setTimeout(() => {
      let searchParam = new URLSearchParams();

      excluding.forEach((i) => searchParam.append("exclude", i));
      searchParam.append("q", value);

      choices
        .setChoices(
          async () => {
            let result = await fetch(url + "?" + searchParam).then((item) =>
              item.json(),
            );
            return result;
          },
          "value",
          "label",
          true,
        )
        .then(() => {
          event.target.parentNode.parentNode.querySelector("input").focus();
        });
    }, 500);
  });

  return choices;
};

var validatePassword = function (pass) {
  return /[A-Z]/.test(pass) && /[a-z]/.test(pass) && /[0-9]/.test(pass);
};
var validateUsername = function (pass) {
  return !/\W/.test(pass);
};
var validateEmail = function (pass) {
  return !/\W/.test(pass);
};
