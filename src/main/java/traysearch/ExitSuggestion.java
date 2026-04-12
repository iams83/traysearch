package traysearch;

import javax.swing.JPopupMenu;

import org.json.JSONException;
import org.json.JSONObject;

import traysearch.rsrc.Resources;

public class ExitSuggestion extends Suggestion {

	public ExitSuggestion(JSONObject jsonObject) throws JSONException {
		super(jsonObject);
	}

	public ExitSuggestion()
	{
		super("Exit", Resources.AppIconMini);
	}

	@Override
	public void run(Modifier modifier, SuggestionObserver observer)
	{
	}

	@Override
	public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver observer) 
	{
	}

	@Override
	public String getHintText() 
	{
		return null;
	}

	@Override
	public Suggestion expand(String displayString) 
	{
		return null;
	}


	@Override
    public boolean canBeSavedInHistory()
    {
        return false;
    }
    
	@Override
    public boolean canBeUsedForTabs()
    {
        return false;
    }

    @Override
	public boolean equals(Object o)
	{
		return o instanceof ExitSuggestion;
	}
}
