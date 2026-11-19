import {createConfirmationPrompt} from './confirmation.js';

// The caller retains the exact download request until this prompt resolves.
export async function enqueueWithDuplicateConfirmation(request,{enqueue,ask}){
  const result=await enqueue(request);
  if(result?.status!=='duplicate')return result;
  if(!await ask(result.existing))return undefined;
  return enqueue({...request,allowDuplicate:true});
}
export function createDuplicatePrompt(dependencies){
  return createConfirmationPrompt(dependencies,'duplicate',existing=>({
    title:existing.active===true?'duplicateActiveTitle':'duplicateTitle',
    subject:existing.title,
    help:existing.active===true?'duplicateActiveHelp':'duplicateHelp',
    confirm:'downloadAgain',
  }));
}
