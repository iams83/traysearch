package traysearch;

import javax.swing.JFrame;
import javax.swing.JMenuItem;

public class ExitAutocompleter implements AutocompleterInterface 
{
	@Override
	public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
	{
		if (text.toLowerCase().equals("exit"))
			autocompleter.publishSuggestions(new ExitSuggestion());
	}

	@Override
	public String getPrefix() 
	{
		return null;
	}

	@Override
	public Suggestion validate(String text, JFrame parent)
	{
		if (text.toLowerCase().equals("exit"))
			return new ExitSuggestion();
		
		return null;
	}

	@Override
	public JMenuItem getSystemTrayMenuItem()
	{
		return null;
	}

}
