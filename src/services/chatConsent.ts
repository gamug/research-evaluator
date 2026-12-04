/** The start of the refusal the backend gives when excerpts would be sent without a confirmation. */
export const CONFIRMATION_REQUIRED = 'Confirmation is required';

// Whether the person has agreed, in this run of the application, to send questions and excerpts
// to DeepSeek. It is kept in memory only: a new run asks again.
let confirmed = false;

/** Whether the notice about what is sent was already accepted in this session. */
export const hasConfirmedChat = () => confirmed;

/** Records that the notice was accepted. */
export const confirmChat = () => {
  confirmed = true;
};

/** Forgets the confirmation, so the next question asks again. For tests. */
export const forgetChatConfirmation = () => {
  confirmed = false;
};
