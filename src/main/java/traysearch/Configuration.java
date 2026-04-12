package traysearch;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileReader;
import java.io.FileWriter;
import java.io.IOException;

import org.json.JSONException;
import org.json.JSONObject;
import org.json.JSONTokener;

import traysearch.file.FileAutocompleter;
import traysearch.file.FileShortcutsAutocompleter;
import traysearch.file.FileSuggestion;
import traysearch.rsrc.Resources;
import traysearch.web.BingSearchAutocompleter;
import traysearch.web.GoogleSearchAutocompleter;
import traysearch.web.WebShortcutsAutocompleter;
import traysearch.web.WikiSearchAutocompleter;

public class Configuration
{

    public final static File TRAY_SEARCH_PREFERENCES_FILE = 
            FileAutocompleter.getFileFromText("%APPDATA%\\TraySearch\\Preferences.json");

    public static void loadPreferences()
    {
        System.out.println("Loading preferences...");
        
        JSONObject object = null;
        
        try
        {
            object = new JSONObject(new JSONTokener(new FileReader(TRAY_SEARCH_PREFERENCES_FILE)));
        }
        catch(FileNotFoundException e)
        {
            // Do nothing
        }
        catch(JSONException e)
        {
            SearchDialog.showMessageDialog(null, e);
        }
        
        if (object != null)
        {
            SearchDialog.isAutofocusEnabled =
                    object.optBoolean("SearchDialog.EnableAutofocus", true);
            
            AutocompleterWorker.googleSearchAutocompleter.setMaxResults(
                    object.optInt("WebSearch.Google.MaxResults", GoogleSearchAutocompleter.DEFAULT_MAX_RESULTS));
            
            AutocompleterWorker.bingSearchAutocompleter.setMaxResults(
                    object.optInt("WebSearch.Bing.MaxResults", BingSearchAutocompleter.DEFAULT_MAX_RESULTS));
            
            AutocompleterWorker.wikiSearchAutocompleter.setMaxResults(
                    object.optInt("WebSearch.Wiki.MaxResults", WikiSearchAutocompleter.DEFAULT_MAX_RESULTS));
            
            String wikiLanguage = object.optString("WebSearch.Wiki.Language");
            
            if (wikiLanguage == null || wikiLanguage.isEmpty())
                AutocompleterWorker.wikiSearchAutocompleter.setLanguage(WikiSearchAutocompleter.DEFAULT_LANGUAGE);
            else
                AutocompleterWorker.wikiSearchAutocompleter.setLanguage(WikiSearchAutocompleter.Language.valueOf(wikiLanguage));

            String fileShortcutFile = object.optString("FileSearch.FileShortcuts"); 
                    
            if (fileShortcutFile == null || fileShortcutFile.isEmpty())
                FileShortcutsAutocompleter.configurationFile = FileShortcutsAutocompleter.DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE;
            else
                FileShortcutsAutocompleter.configurationFile = new File(fileShortcutFile); 

            String webShortcutFile = object.optString("FileSearch.WebShortcuts"); 
                    
            if (webShortcutFile == null || webShortcutFile.isEmpty())
                WebShortcutsAutocompleter.configurationFile = WebShortcutsAutocompleter.DEFAULT_TRAY_SEARCH_CONFIGURATION_FILE;
            else
                WebShortcutsAutocompleter.configurationFile = new File(webShortcutFile); 
               
            String fileSuggestionEditApplication = object.optString("FileSuggestion.EditApplication"); 
            
            if (fileSuggestionEditApplication == null || !new File(fileSuggestionEditApplication).exists())
            {
                File editApplicationFile = listDefaultEditApplications();
                
                if (editApplicationFile != null)
                {
                    FileSuggestion.editApplication = editApplicationFile;
                    FileSuggestion.editIcon = FileSuggestion.fileSystemView.getSystemIcon(FileSuggestion.editApplication);
                }
                else
                {
                    FileSuggestion.editApplication = null;
                    FileSuggestion.editIcon = Resources.EditIcon;
                }
            }
            else
            {
                FileSuggestion.editApplication = new File(fileSuggestionEditApplication);
                FileSuggestion.editIcon = FileSuggestion.fileSystemView.getSystemIcon(FileSuggestion.editApplication);
            }
        
            String fileSuggestionMediaPlayerApplication = object.optString("FileSuggestion.MediaPlayerApplication"); 
            
            if (fileSuggestionMediaPlayerApplication == null || !new File(fileSuggestionMediaPlayerApplication).exists())
            {
                File mediaPlayerApplicationFile = listDefaultMediaPlayerApplications();
                
                if (mediaPlayerApplicationFile != null)
                {
                    FileSuggestion.mediaPlayerApplication = mediaPlayerApplicationFile;
                    FileSuggestion.mediaIcon = FileSuggestion.fileSystemView.getSystemIcon(FileSuggestion.mediaPlayerApplication);
                }
                else
                {
                    FileSuggestion.mediaPlayerApplication = null;
                    FileSuggestion.mediaIcon = Resources.MediaIcon;
                }
            }
            else
            {
                FileSuggestion.mediaPlayerApplication = new File(fileSuggestionMediaPlayerApplication);
                FileSuggestion.mediaIcon = FileSuggestion.fileSystemView.getSystemIcon(FileSuggestion.mediaPlayerApplication);
            }
            
            FileSuggestion.mediaFileExtensions = new String[] { 
            		".aif",
            		".cda", 
            		".mid", 
            		".midi", 
            		".mp3", 
            		".mpa", 
            		".ogg", 
            		".wav", 
            		".wma", 
            		".avi", 
            		".3g2",
            		".3gp",
            		".avi",
            		".flv",
            		".h264",
            		".m4v",
            		".mkv",
            		".mov",
            		".mp4",
            		".mpg",
            		".mpeg",
            		".rm",
            		".swf",
            		".vob",
            		".wmv",
            		};
            
            object.optJSONArray("FileSuggestion.MediaPlayerExtensions");
    	}
    }

    private static File listDefaultEditApplications()
    {
        File notepadppFile = new File("C:\\Program Files (x86)\\Notepad++\\notepad++.exe"); 
        
        if (notepadppFile.exists())
            return notepadppFile;
        
        // %USERPROFILE%\AppData\Local\atom\app-1.12.7\atom.exe
        
        File atomFolder = new File(System.getenv("USERPROFILE") + "\\AppData\\Local\\atom");
        
        if (atomFolder.exists())
        {
            for (File versionFolder : atomFolder.listFiles())
            {
                if (versionFolder.isDirectory())
                {
                    File atomExecutable = new File(versionFolder.toString() + "\\atom.exe");
                    
                    if (atomExecutable.exists())
                        return atomExecutable;
                }
            }
        }
        
        return null;
    }

    private static File listDefaultMediaPlayerApplications()
    {
        File vlcFile = new File("C:\\Program Files\\VideoLAN\\VLC\\vlc.exe"); 
        
        if (vlcFile.exists())
            return vlcFile;

        File wmplayerFile = new File("C:\\Program Files (x86)\\Windows Media Player\\wmplayer.exe"); 
        
        if (wmplayerFile.exists())
            return wmplayerFile;
        
        return null;
    }

    public static void savePreferences()
    {
        JSONObject object = new JSONObject();
        
        object.put("SearchDialog.EnableAutofocus", SearchDialog.isAutofocusEnabled);
        
        object.put("WebSearch.Google.MaxResults", AutocompleterWorker.googleSearchAutocompleter.getMaxResults());
        object.put("WebSearch.Bing.MaxResults", AutocompleterWorker.bingSearchAutocompleter.getMaxResults());
        object.put("WebSearch.Wiki.MaxResults", AutocompleterWorker.wikiSearchAutocompleter.getMaxResults());
        
        object.put("WebSearch.Wiki.Language", AutocompleterWorker.wikiSearchAutocompleter.getLanguage().toString());
        
        if (FileShortcutsAutocompleter.configurationFile.exists())
            object.put("FileSearch.FileShortcuts", FileShortcutsAutocompleter.configurationFile.toString());
        
        if (WebShortcutsAutocompleter.configurationFile.exists())
            object.put("FileSearch.WebShortcuts", WebShortcutsAutocompleter.configurationFile.toString());
        
        if (FileSuggestion.editApplication != null)
            object.put("FileSuggestion.EditApplication", FileSuggestion.editApplication.toString());
        
        try
        {
        	if (!TRAY_SEARCH_PREFERENCES_FILE.getParentFile().exists())
        		TRAY_SEARCH_PREFERENCES_FILE.getParentFile().mkdirs();
        	
            FileWriter fw = new FileWriter(TRAY_SEARCH_PREFERENCES_FILE);
            fw.write(object.toString(4));
            fw.close();
        }
        catch(JSONException | IOException e)
        {
            SearchDialog.showMessageDialog(null, e);
        }
    }
    
}
