Anyway i am planning to integrate the normalisation steps to produce better normalised edition after the collated edtion. 
in order to do that, I want you to build me a web application using fast api and react. 
what is app will do is that:

* it will have a landing page
* on that landing page you will get a button saying get the normalised edition
* once user press that button it will take the user to another page
* in that page user will see another add edition button
* once user press that button it will give you text copy or file upload option
* as you upload the edition it will go through normalize_corpus function from here https://github.com/WeBuddhist/botok-rs and proceed with your text.
* you can write the name of edition or by default it will be ED{n}
* as you load the edititon it will get listed
* each list item has open button
* once you open the edition u will see the text and three normalisation button 
* as you press the normalisation button, it will run the normalisation at the background and once finished it will show u all the syllable or word which has normalisation options. you can apply all or you can apply indiviaaylly.
* once you done that you can save you text and move to next normalisation and later next edition
* after that you will run all the exisiting step in this folder to get the normalised edition and its appratus